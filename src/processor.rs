use pinocchio::{error::ProgramError, AccountView, Address, ProgramResult};

use crate::instructions::{initialize, swap};

/// Instruction discriminators
const INITIALIZE: u8 = 0;
const SWAP: u8 = 1;

/// Main instruction dispatcher.
///
/// Reads the first byte as a discriminator and routes to the
/// appropriate instruction handler.
pub fn process_instruction(
    program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let (discriminator, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match *discriminator {
        INITIALIZE => initialize::process_initialize(program_id, accounts, data),
        SWAP => swap::process_swap(accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
