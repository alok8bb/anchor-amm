# Solana AMM Program

A simple Automated Market Maker (AMM) program built on Solana using Anchor framework as part of the @turbin3 cohort.

## Instructions

### 1. Initialize
Creates a new AMM pool for two tokens.

**Accounts:**
- `signer` - The account paying for initialization
- `mint_x` - First token mint
- `mint_y` - Second token mint
- `mint_lp` - LP token mint (created during initialization)
- `config` - AMM configuration account
- `vault_x` - Vault for token X
- `vault_y` - Vault for token Y

**Parameters:**
- `seed` - Unique seed for the pool
- `fee` - Trading fee (in basis points)
- `authority` - Optional authority for pool management

### 2. Deposit
Add liquidity to the pool and receive LP tokens.

**Accounts:**
- `signer` - Liquidity provider
- `mint_x`, `mint_y` - Token mints
- `mint_lp` - LP token mint
- `config` - AMM configuration
- `vault_x`, `vault_y` - Pool vaults
- `user_ata_mint_x`, `user_ata_mint_y` - User token accounts
- `user_lp_ata` - User LP token account

**Parameters:**
- `amount` - Amount of LP tokens to mint
- `max_x`, `max_y` - Maximum amounts of tokens to deposit

### 3. Swap
Swap tokens using the constant product formula.

**Accounts:**
- `signer` - User performing the swap
- `mint_x`, `mint_y` - Token mints
- `config` - AMM configuration
- `mint_lp` - LP token mint
- `vault_x`, `vault_y` - Pool vaults
- `user_ata_mint_x`, `user_ata_mint_y` - User token accounts

**Parameters:**
- `is_x` - Whether swapping token X for Y (true) or Y for X (false)
- `amount_in` - Amount of input tokens
- `min_amount_out` - Minimum amount of output tokens (slippage protection)

### 4. Withdraw
Remove liquidity by burning LP tokens and receiving back underlying tokens.

**Accounts:**
- `signer` - LP token holder
- `mint_x`, `mint_y` - Token mints
- `config` - AMM configuration
- `mint_lp` - LP token mint
- `vault_x`, `vault_y` - Pool vaults
- `user_ata_mint_x`, `user_ata_mint_y` - User token accounts
- `user_lp_ata` - User LP token account

**Parameters:**
- `amount` - Amount of LP tokens to burn
- `min_x`, `min_y` - Minimum amounts of tokens to receive

## State Accounts

### Config
```rust
pub struct Config {
    pub seed: u64,           // Unique pool identifier
    pub authority: Option<Pubkey>, // Optional pool authority
    pub fee: u16,            // Trading fee in basis points
    pub mint_x: Pubkey,      // Token X mint
    pub mint_y: Pubkey,      // Token Y mint
    pub locked: bool,        // Pool lock status
    pub config_bump: u8,     // Config PDA bump
    pub lp_bump: u8,         // LP mint PDA bump
}
```

#