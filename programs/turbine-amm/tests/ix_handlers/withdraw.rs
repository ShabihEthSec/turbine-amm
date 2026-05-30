use {
    anchor_lang::{prelude::*, InstructionData},
    anchor_spl::{
        associated_token::{self, ID as ASSOCIATED_TOKEN_PROGRAM_ID},
        token::ID as TOKEN_PROGRAM_ID,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::Instruction,
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_system_interface::program::ID as SYSTEM_PROGRAM_ID,
};

type Address = Pubkey;

pub fn create_withdraw_ix(
    mut _svm: &mut LiteSVM,
    payer: &Keypair,
    mint_x: Pubkey,
    mint_y: Pubkey,
    mint_lp: Pubkey,
    config: Pubkey,
    vault_x: Pubkey,
    vault_y: Pubkey,
) -> Instruction {
    let user: Address = payer.pubkey();
    let user_x: Address = associated_token::get_associated_token_address(&user, &mint_x);
    let user_y: Address = associated_token::get_associated_token_address(&user, &mint_y);
    let user_lp: Address = associated_token::get_associated_token_address(&user, &mint_lp);

    Instruction::new_with_bytes(
        turbine_amm::id(),
        &turbine_amm::instruction::Withdraw {
            amount: 10_000_000,
            min_x: 5_000_000,
            min_y: 5_000_000,
        }
        .data(),
        turbine_amm::accounts::Withdraw {
            user,
            mint_x,
            mint_y,
            config,
            mint_lp,
            vault_x,
            vault_y,
            user_x,
            user_y,
            user_lp,
            token_program: TOKEN_PROGRAM_ID,
            associated_token_program: ASSOCIATED_TOKEN_PROGRAM_ID,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
    )
}
