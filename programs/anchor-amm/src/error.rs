use anchor_lang::prelude::*;

#[error_code]
pub enum AMMError {
    #[msg("Pool is locked")]
    PoolLocked,

    #[msg("Maximum slippage exceeded")]
    SlippageExceeded,
    
    #[msg("Invalid amount")]
    InvalidAmount,
}
