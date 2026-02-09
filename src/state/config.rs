/// Maximum number of supported protocols
pub const MAX_PROTOCOLS: usize = 16;

/// Size of the Config account data:
/// admin (32) + supported_protocols (32 * MAX_PROTOCOLS) + protocol_count (1) + bump (1)
pub const CONFIG_SIZE: usize = 32 + (32 * MAX_PROTOCOLS) + 1 + 1;

/// Config PDA seed
pub const CONFIG_SEED: &[u8] = b"config";

/// On-chain config account storing admin authority and whitelisted protocols.
pub struct Config {
    /// The admin authority pubkey (32 bytes)
    pub admin: [u8; 32],
    /// List of whitelisted protocol program IDs
    pub supported_protocols: [[u8; 32]; MAX_PROTOCOLS],
    /// Number of active protocols in the list
    pub protocol_count: u8,
    /// PDA bump seed
    pub bump: u8,
}

impl Config {
    /// Deserialize Config from a raw byte slice.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < CONFIG_SIZE {
            return None;
        }

        let mut admin = [0u8; 32];
        admin.copy_from_slice(&data[0..32]);

        let mut supported_protocols = [[0u8; 32]; MAX_PROTOCOLS];
        for i in 0..MAX_PROTOCOLS {
            let start = 32 + (i * 32);
            supported_protocols[i].copy_from_slice(&data[start..start + 32]);
        }

        let protocol_count = data[32 + (32 * MAX_PROTOCOLS)];
        let bump = data[32 + (32 * MAX_PROTOCOLS) + 1];

        Some(Config {
            admin,
            supported_protocols,
            protocol_count,
            bump,
        })
    }

    /// Check if a given program ID (as bytes) is in the supported protocols list.
    pub fn is_supported(&self, program_id: &[u8; 32]) -> bool {
        for i in 0..self.protocol_count as usize {
            if self.supported_protocols[i] == *program_id {
                return true;
            }
        }
        false
    }
}
