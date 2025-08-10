#![allow(unexpected_cfgs)]

use anchor_lang::prelude::*;

declare_id!("Efk1mRRyu4NX1Efr3D8VmpSCYuSbRjyjqaKxrrPmKzCd");

#[program]
pub mod counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter_account;

        counter.number = 0;
        counter.owner = ctx.accounts.signer.key();

        Ok(())
    }

    pub fn increment(ctx: Context<State>) -> Result<()> {
        ctx.accounts.counter_account.number += 1;
        Ok(())
    }

    pub fn decrement(ctx: Context<State>) -> Result<()> {
        ctx.accounts.counter_account.number -= 1;
        Ok(())
    }

}

#[derive(Accounts)]
pub struct Initialize <'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Counter::INIT_SPACE,
        seeds = [b"counter"],
        bump
    )]
    pub counter_account: Account<'info, Counter>,
    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
pub struct State <'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        constraint = counter_account.owner == signer.key(),
        seeds = [b"counter"],
        bump
    )]
    pub counter_account: Account<'info, Counter>,
    pub system_program: Program<'info, System>
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub owner: Pubkey,
    pub number: u64,
}