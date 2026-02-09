use pinocchio::{error::ProgramError, AccountView, ProgramResult};
use solana_account_view::AccountView as BeethovenAccountView;

use beethoven::{try_from_swap_context, Swap};

use crate::state::Config;

/// Process the Swap instruction.
///
/// Routes a token swap through any supported DEX protocol using Beethoven's
/// protocol-agnostic CPI routing.
///
/// Instruction data layout (after discriminator byte):
///   - in_amount: u64 (8 bytes, LE)
///   - minimum_out_amount: u64 (8 bytes, LE)
///   - protocol_data_len: u32 (4 bytes, LE)
///   - protocol_data: [u8; protocol_data_len]
///
/// Accounts:
///   0. `[]` Config PDA (readonly, to verify protocol is supported)
///   1..N `[]` Remaining accounts passed to Beethoven for CPI routing.
///         The first remaining account must be the target protocol's program ID.
pub fn process_swap(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    // We need at least the config account and one remaining account (the protocol program)
    if accounts.len() < 2 {
        return Err(ProgramError::NotEnoughAccountKeys);
    }

    let config_account = &accounts[0];
    let remaining_accounts = &accounts[1..];

    // ── Parse instruction data ──
    // 8 (in_amount) + 8 (min_out) + 4 (proto_data_len) = 20 minimum bytes
    if data.len() < 20 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let in_amount = u64::from_le_bytes(
        data[0..8]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );

    let minimum_out_amount = u64::from_le_bytes(
        data[8..16]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );

    let protocol_data_len = u32::from_le_bytes(
        data[16..20]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    ) as usize;

    if data.len() < 20 + protocol_data_len {
        return Err(ProgramError::InvalidInstructionData);
    }

    let protocol_data = &data[20..20 + protocol_data_len];

    // ── Validate protocol is supported ──
    let config_data = unsafe { config_account.borrow_unchecked() };
    let config = Config::from_bytes(config_data).ok_or(ProgramError::InvalidAccountData)?;

    // The first remaining account is the target protocol program ID
    let target_program_key: &[u8; 32] = remaining_accounts[0]
        .address()
        .as_ref()
        .try_into()
        .map_err(|_| ProgramError::InvalidAccountData)?;
    if !config.is_supported(target_program_key) {
        return Err(ProgramError::InvalidArgument); // Unsupported protocol
    }

    // ── Route via Beethoven ──
    // Pinocchio's AccountView and Beethoven's solana-account-view's AccountView share
    // the same in-memory layout (both are thin wrappers over the SBF account data
    // pointers), so we can safely transmute the slice.
    let beethoven_accounts: &[BeethovenAccountView] = unsafe {
        core::slice::from_raw_parts(
            remaining_accounts.as_ptr() as *const BeethovenAccountView,
            remaining_accounts.len(),
        )
    };

    // Auto-detect the protocol and get a typed swap context
    let swap_ctx = try_from_swap_context(beethoven_accounts)?;

    // Parse protocol-specific swap data from the context
    let swap_data = swap_ctx.try_from_swap_data(protocol_data)?;

    // Execute the swap CPI via Beethoven
    beethoven::SwapContext::swap(&swap_ctx, in_amount, minimum_out_amount, &swap_data)?;

    Ok(())
}
