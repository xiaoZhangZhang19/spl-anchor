// 导入 Anchor 框架的核心功能模块
use anchor_lang::prelude::*;
// 导入关联代币账户程序，用于创建和管理关联代币账户
use anchor_spl::associated_token::AssociatedToken;
// 导入 Token-2022 程序（新版 SPL Token 程序）及其转账指令
use anchor_spl::token_2022::{self, Token2022, TransferChecked};
// 导入代币接口，包括铸币账户和代币账户类型
use anchor_spl::token_interface::{Mint, TokenAccount};

// 声明程序 ID（部署到 Solana 区块链上的程序地址）
declare_id!("AQkWeJJmQtsXbznwx65CGVZp9dQmyecDXA9f64GvrpVT");

/// 空投数量：5 个代币（包含 9 位小数）
/// 实际值为 5_000_000_000 = 5 * 10^9
const AIRDROP_AMOUNT: u64 = 5_000_000_000;
/// 代币的小数位数（9 位小数）
const TOKEN_DECIMALS: u8 = 9;

// 定义 Anchor 程序模块
#[program]
pub mod pxsol_spl_anchor {
    use super::*;

    /// 向用户空投 SPL 代币
    ///
    /// 任何人都可以调用此指令从空投池中接收代币。
    /// 用户只需支付交易费用，无需其他权限。
    pub fn airdrop(ctx: Context<Airdrop>) -> Result<()> {
        // 构建签名种子用于 PDA（程序派生地址）签名
        // 使用空字节数组和 bump seed 来生成有效的签名者
        let signer_seeds_flat = &[&[][..], &[ctx.bumps.mana_auth]];
        let signer_seeds = &[&signer_seeds_flat[..]];

        // 获取 Token-2022 程序的账户信息
        let cpi_program = ctx.accounts.token_program.to_account_info();
        // 构建转账指令所需的账户结构
        let cpi_account = TransferChecked {
            from: ctx.accounts.mana_spla.to_account_info(),      // 源账户（空投池）
            mint: ctx.accounts.mint.to_account_info(),            // 代币铸币账户
            to: ctx.accounts.user_spla.to_account_info(),         // 目标账户（用户）
            authority: ctx.accounts.mana_auth.to_account_info(),  // 授权账户（PDA）
        };
        // 创建跨程序调用（CPI）上下文，使用 PDA 作为签名者
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_account, signer_seeds);
        // 执行带检查的代币转账（验证小数位数和代币类型）
        token_2022::transfer_checked(cpi_ctx, AIRDROP_AMOUNT, TOKEN_DECIMALS)?;

        // 返回成功
        Ok(())
    }
}

// 定义空投指令所需的账户结构
#[derive(Accounts)]
pub struct Airdrop<'info> {
    /// 用户账户（调用者）
    /// mut: 标记为可变，因为需要支付账户创建费用
    #[account(mut)]
    pub user: Signer<'info>,

    /// 用户的关联代币账户（SPL Token Account）
    /// init_if_needed: 如果账户不存在则自动创建
    /// payer = user: 由用户支付账户创建的租金费用
    /// associated_token::mint: 关联的代币铸币账户
    /// associated_token::authority: 账户所有者为用户
    /// associated_token::token_program: 使用 Token-2022 程序
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = mint,
        associated_token::authority = user,
        associated_token::token_program = token_program,
    )]
    pub user_spla: InterfaceAccount<'info, TokenAccount>,

    /// Mana 程序账户（本程序自身的引用）
    /// constraint: 验证程序 ID 必须匹配本程序的 ID
    #[account(
        constraint = mana.key() == crate::ID @ ErrorCode::InvalidManaProgram
    )]
    pub mana: Program<'info, crate::program::PxsolSplAnchor>,

    /// Mana 授权账户（PDA - 程序派生地址）
    /// seeds = [b""]: 使用空字节数组作为种子
    /// bump: 使用 bump seed 确保地址有效
    /// seeds::program: 指定用于派生 PDA 的程序
    #[account(
        seeds = [b""],
        bump,
        seeds::program = mana.key(),
    )]
    pub mana_auth: SystemAccount<'info>,

    /// Mana 的关联代币账户（空投池）
    /// mut: 标记为可变，因为需要转出代币
    /// 此账户存储待空投的代币
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = mana_auth,
        associated_token::token_program = token_program,
    )]
    pub mana_spla: InterfaceAccount<'info, TokenAccount>,

    /// 代币铸币账户，定义了代币的属性
    pub mint: InterfaceAccount<'info, Mint>,

    /// Token-2022 程序（新版 SPL Token 程序）
    pub token_program: Program<'info, Token2022>,

    /// 关联代币程序，用于创建和管理关联代币账户
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// Solana 系统程序，用于基础操作如账户创建
    pub system_program: Program<'info, System>,
}

// 定义程序的自定义错误代码
#[error_code]
pub enum ErrorCode {
    /// 当提供的 mana 程序 ID 与预期不匹配时抛出此错误
    #[msg("Invalid mana program")]
    InvalidManaProgram,
}
