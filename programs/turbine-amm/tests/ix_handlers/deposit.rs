use {
    anchor_lang::{prelude::*, InstructionData},
    anchor_spl::{
        associated_token::{self, ID as ASSOCIATED_TOKEN_PROGRAM_ID},
        token::ID as TOKEN_PROGRAM_ID,
    },
    litesvm::LiteSVM,
    litesvm_token::{CreateAssociatedTokenAccount, MintTo},
    solana_keypair::Keypair,
    solana_message::Instruction,
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_system_interface::program::ID as SYSTEM_PROGRAM_ID,
};

type Address = Pubkey;

pub fn create_deposit_ix(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint_x: Pubkey,
    mint_y: Pubkey,
    mint_lp: Pubkey,
    config: Pubkey,
    vault_x: Pubkey,
    vault_y: Pubkey,
) -> Instruction {
    let user: Address = payer.pubkey();

    // Create ATA for Token X and mint some initial tokens to the user
    let user_x: Address = CreateAssociatedTokenAccount::new(svm, payer, &mint_x)
        .owner(&user)
        .send()
        .unwrap();

    MintTo::new(svm, payer, &mint_x, &user_x, 1000000000)
        .send()
        .unwrap();

    // Create ATA for Token Y and mint some initial tokens to the user
    let user_y: Address = CreateAssociatedTokenAccount::new(svm, payer, &mint_y)
        .owner(&user)
        .send()
        .unwrap();

    MintTo::new(svm, payer, &mint_y, &user_y, 1000000000)
        .send()
        .unwrap();

    // Derive the user's LP token account address
    let user_lp: Address = associated_token::get_associated_token_address(&user, &mint_lp);

    // Build the Deposit instruction
    Instruction::new_with_bytes(
        turbine_amm::id(),
        &turbine_amm::instruction::Deposit {
            amount: 100_000_000,
            max_x: 200_000_000,
            max_y: 200_000_000,
        }
        .data(),
        turbine_amm::accounts::Deposit {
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
