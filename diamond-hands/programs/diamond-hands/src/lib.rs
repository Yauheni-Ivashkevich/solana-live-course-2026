use anchor_lang::prelude::*;

declare_id!("Dh3ghwJzES7ZU8vsYMf1vPWt9i9g599vKVfCGZc3x8jo");

#[program]
pub mod diamond_hands {
    use super::*;

    // Инициализация PDA-аккаунта
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;
        msg!("Counter initialized with value 0");
        Ok(())
    }

    // Увеличение значения
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count += 1;
        msg!("Current count: {}", counter.count);
        Ok(())
    }
}

// Контекст создания PDA
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + 8, // 8 байт (Anchor discriminator) + 8 байт (u64)
        seeds = [b"counter", user.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, CounterAccount>,

    pub system_program: Program<'info, System>,
}

// Контекст модификации PDA
#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut,
        seeds = [b"counter", user.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, CounterAccount>,
    pub user: Signer<'info>,
}

// Структура хранилища данных
#[account]
pub struct CounterAccount {
    pub count: u64,
}
