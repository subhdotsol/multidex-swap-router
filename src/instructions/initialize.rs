use pinocchio::{
    cpi::{Seed, Signer},
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_system::create_account_with_minimum_balance_signed;

use crate::state::{CONFIG_SEED, CONFIG_SIZE, MAX_PROTOCOLS};

/// Process the Initialize instruction.
///
/// Creates the Config PDA and sets up admin + initial supported protocols.
///
/// Instruction data layout (after discriminator byte):
///   - bump: u8
///   - protocol_count: u8
///   - protocols: [u8; 32] * protocol_count
///
/// Accounts:
///   0. `[signer, writable]` Admin / payer
///   1. `[writable]` Config PDA (to be created)
///   2. `[]` System Program
pub fn process_initialize(
    program_id: &Address,
    accounts: &[AccountView],
    data: &[u8],
) -> ProgramResult {
    // Parse accounts
    let [admin, config_account, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Admin must be a signer
    assert!(admin.is_signer(), "Admin must be signer");

    // Parse instruction data: bump (1) + protocol_count (1) + protocols (32 * count)
    if data.len() < 2 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let bump = data[0];
    let protocol_count = data[1] as usize;

    if protocol_count > MAX_PROTOCOLS {
        return Err(ProgramError::InvalidInstructionData);
    }

    let expected_data_len = 2 + (protocol_count * 32);
    if data.len() < expected_data_len {
        return Err(ProgramError::InvalidInstructionData);
    }

    // Build PDA signer seeds
    let bump_bytes = [bump];
    let seeds: [Seed; 2] = [Seed::from(CONFIG_SEED), Seed::from(&bump_bytes as &[u8])];
    let signers = [Signer::from(seeds.as_slice())];

    // Create the Config PDA account
    create_account_with_minimum_balance_signed(
        config_account,
        CONFIG_SIZE,
        program_id,
        admin,
        None,
        &signers,
    )?;

    // Populate config state
    let mut supported_protocols = [[0u8; 32]; MAX_PROTOCOLS];
    for i in 0..protocol_count {
        let start = 2 + (i * 32);
        supported_protocols[i].copy_from_slice(&data[start..start + 32]);
    }

    // Write config data to account
    // SAFETY: we just created this account, no active borrows
    let account_data = unsafe { config_account.borrow_unchecked_mut() };

    // Write admin pubkey
    account_data[0..32].copy_from_slice(admin.address().as_ref());

    // Write supported protocols
    for i in 0..MAX_PROTOCOLS {
        let start = 32 + (i * 32);
        account_data[start..start + 32].copy_from_slice(&supported_protocols[i]);
    }

    // Write protocol count and bump
    account_data[32 + (32 * MAX_PROTOCOLS)] = protocol_count as u8;
    account_data[32 + (32 * MAX_PROTOCOLS) + 1] = bump;

    Ok(())
}
