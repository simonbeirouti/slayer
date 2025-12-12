use anchor_lang::prelude::*;

#[account]
pub struct ParticipantProgress {
    /// Participant's wallet public key
    pub participant: Pubkey,
    
    /// Campaign reference
    pub campaign: Pubkey,
    
    /// Bitmap of completed modules (supports up to 256 modules)
    /// Each bit represents a module: 1 = completed, 0 = not completed
    pub completed_modules: Vec<u8>,
    
    /// Whether NFT has been minted for this participant
    pub nft_minted: bool,
    
    /// Timestamp when participant registered
    pub registered_at: i64,
    
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl ParticipantProgress {
    /// Calculate space needed for ParticipantProgress account
    /// 8 (discriminator) + 32 (participant) + 32 (campaign)
    /// + 4 + 32 (completed_modules vec, supports 256 modules)
    /// + 1 (nft_minted) + 8 (registered_at) + 1 (bump)
    pub const LEN: usize = 8 + 32 + 32 + 4 + 32 + 1 + 8 + 1;
    
    /// Initialize the completed modules bitmap for a given number of modules
    pub fn init_completed_modules(total_modules: u8) -> Vec<u8> {
        // Calculate number of bytes needed (1 byte = 8 modules)
        let bytes_needed = ((total_modules as usize + 7) / 8).max(1);
        vec![0u8; bytes_needed]
    }
    
    /// Mark a module as completed
    pub fn mark_module_completed(&mut self, module_id: u8) {
        let byte_index = (module_id / 8) as usize;
        let bit_index = module_id % 8;
        
        if byte_index < self.completed_modules.len() {
            self.completed_modules[byte_index] |= 1 << bit_index;
        }
    }
    
    /// Check if a module is completed
    pub fn is_module_completed(&self, module_id: u8) -> bool {
        let byte_index = (module_id / 8) as usize;
        let bit_index = module_id % 8;
        
        if byte_index < self.completed_modules.len() {
            (self.completed_modules[byte_index] & (1 << bit_index)) != 0
        } else {
            false
        }
    }
    
    /// Check if all modules are completed
    pub fn all_modules_completed(&self, total_modules: u8) -> bool {
        for module_id in 0..total_modules {
            if !self.is_module_completed(module_id) {
                return false;
            }
        }
        true
    }
    
    /// Count number of completed modules
    pub fn count_completed_modules(&self, total_modules: u8) -> u8 {
        let mut count = 0;
        for module_id in 0..total_modules {
            if self.is_module_completed(module_id) {
                count += 1;
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_module_completion_tracking() {
        let mut progress = ParticipantProgress {
            participant: Pubkey::default(),
            campaign: Pubkey::default(),
            completed_modules: ParticipantProgress::init_completed_modules(10),
            nft_minted: false,
            registered_at: 0,
            bump: 0,
        };
        
        // Initially no modules completed
        assert!(!progress.is_module_completed(0));
        assert!(!progress.is_module_completed(5));
        
        // Mark some modules as completed
        progress.mark_module_completed(0);
        progress.mark_module_completed(5);
        progress.mark_module_completed(9);
        
        assert!(progress.is_module_completed(0));
        assert!(progress.is_module_completed(5));
        assert!(progress.is_module_completed(9));
        assert!(!progress.is_module_completed(1));
        
        assert_eq!(progress.count_completed_modules(10), 3);
        assert!(!progress.all_modules_completed(10));
    }
    
    #[test]
    fn test_all_modules_completed() {
        let mut progress = ParticipantProgress {
            participant: Pubkey::default(),
            campaign: Pubkey::default(),
            completed_modules: ParticipantProgress::init_completed_modules(3),
            nft_minted: false,
            registered_at: 0,
            bump: 0,
        };
        
        progress.mark_module_completed(0);
        progress.mark_module_completed(1);
        progress.mark_module_completed(2);
        
        assert!(progress.all_modules_completed(3));
        assert_eq!(progress.count_completed_modules(3), 3);
    }
}
