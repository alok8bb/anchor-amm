#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{mint_to, transfer_checked, Mint, MintTo, Token, TokenAccount, TransferChecked},
};
use constant_product_curve::ConstantProduct;

use crate::{error::AMMError, Config};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    pub mint_x: Account<'info, Mint>,
    pub mint_y: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"lp", config.key().as_ref()],
        bump,
    )]
    pub mint_lp: Account<'info, Mint>,

    #[account(
        seeds = [b"config", config.seed.to_le_bytes().as_ref()],
        bump,
        has_one = mint_x,
        has_one = mint_y
    )]
    pub config: Account<'info, Config>,

    #[account(
           associated_token::mint = mint_x,
           associated_token::authority = config,
           associated_token::token_program = token_program,
       )]
    pub vault_x: Account<'info, TokenAccount>,

    #[account(
              associated_token::mint = mint_x,
              associated_token::authority = config,
              associated_token::token_program = token_program,
          )]
    pub vault_y: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = signer,
        associated_token::token_program = token_program,
    )]
    pub user_ata_mint_x: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = signer,
        associated_token::token_program = token_program,

    )]
    pub user_ata_mint_y: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_lp,
        associated_token::authority = signer,
        associated_token::token_program = token_program,
    )]
    pub user_lp_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> Deposit<'info> {
    pub fn deposit(&mut self, amount: u64, max_x: u64, max_y: u64) -> Result<()> {
        require!(!self.config.locked, AMMError::PoolLocked);
        let is_first_deposit =
            self.mint_lp.supply == 0 && self.vault_x.amount == 0 && self.vault_y.amount == 0;

        let (x, y) = match is_first_deposit {
            // set max values if true
            true => (max_x, max_y),
            // calculate the amounts that can be deposited with constant product thingy
            false => {
                let amounts = ConstantProduct::xy_deposit_amounts_from_l(
                    self.vault_x.amount,
                    self.vault_y.amount,
                    self.mint_lp.supply,
                    amount,
                    6,
                )
                .unwrap();
                (amounts.x, amounts.y)
            }
        };

        require!(x <= max_x && y <= max_y, AMMError::SlippageExceeded);

        // deposit both tokens
        self.deposit_tokens(true, x)?;
        self.deposit_tokens(false, y)?;

        let cpi_program = self.token_program.to_account_info();
        let cpi_accounts = MintTo {
            authority: self.config.to_account_info(),
            to: self.user_lp_ata.to_account_info(),
            mint: self.mint_lp.to_account_info(),
        };
        let seeds: &[&[u8]; 3] = &[
            &b"config"[..],
            &self.config.seed.to_le_bytes(),
            &[self.config.config_bump],
        ];

        let signer_seeds: &[&[&[u8]]] = &[&seeds[..]];

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);

        mint_to(cpi_context, amount)?;

        Ok(())
    }

    pub fn deposit_tokens(&mut self, is_x: bool, amount: u64) -> Result<()> {
        let cpi_program = self.token_program.to_account_info();

        let cpi_accounts = TransferChecked {
            authority: self.signer.to_account_info(),
            from: if is_x {
                self.user_ata_mint_x.to_account_info()
            } else {
                self.user_ata_mint_y.to_account_info()
            },
            to: if is_x {
                self.vault_x.to_account_info()
            } else {
                self.vault_y.to_account_info()
            },
            mint: if is_x {
                self.mint_x.to_account_info()
            } else {
                self.mint_y.to_account_info()
            },
        };

        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);

        let decimals = if is_x {
            self.mint_x.decimals
        } else {
            self.mint_y.decimals
        };

        transfer_checked(cpi_context, amount, decimals)?;
        Ok(())
    }
}
