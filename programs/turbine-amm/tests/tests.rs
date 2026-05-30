use {
    anchor_spl::associated_token,
    litesvm::LiteSVM,
    litesvm_token::CreateMint,
    solana_keypair::Keypair,
    solana_message::{Instruction, Message, VersionedMessage},
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

mod ix_handlers;
use ix_handlers::*;

fn send(
    svm: &mut LiteSVM,
    ixs: &[Instruction],
    payer: &Keypair,
    signers: &[&Keypair],
) -> litesvm::types::TransactionResult {
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(ixs, Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    svm.send_transaction(tx)
}

// Setup function to initialize LiteSVM and return the necessary state
fn setup() -> (
    LiteSVM,
    Keypair,
    Pubkey, // mint_x
    Pubkey, // mint_y
    Pubkey, // config
    Pubkey, // mint_lp
    Pubkey, // vault_x
    Pubkey, // vault_y
) {
    let program_id: Pubkey = turbine_amm::id();
    let payer: Keypair = Keypair::new();
    let mut svm: LiteSVM = LiteSVM::new();
    let bytes: &[u8] = include_bytes!("../../../target/deploy/turbine_amm.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let mint_x: Pubkey = CreateMint::new(&mut svm, &payer)
        .decimals(6)
        .authority(&payer.pubkey())
        .send()
        .unwrap();

    let mint_y: Pubkey = CreateMint::new(&mut svm, &payer)
        .decimals(6)
        .authority(&payer.pubkey())
        .send()
        .unwrap();

    let config: Pubkey =
        Pubkey::find_program_address(&[b"config", 123u64.to_le_bytes().as_ref()], &program_id).0;
    let mint_lp: Pubkey = 
        Pubkey::find_program_address(&[b"lp", config.as_ref()], &program_id).0;

    let vault_x: Pubkey = associated_token::get_associated_token_address(&config, &mint_x);
    let vault_y: Pubkey = associated_token::get_associated_token_address(&config, &mint_y);

    (svm, payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y)
}

#[test]
fn test_initialize() {
    let (mut svm, payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y) = setup();

    let instruction: Instruction = create_initialise_ix(
        &mut svm, &payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y,
    );
    let res = send(&mut svm, &[instruction], &payer, &[&payer]);
    assert!(res.is_ok());
}

#[test]
pub fn test_deposit() {
    let (mut svm, payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y) = setup();
    let init_ix = create_initialise_ix(&mut svm, &payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y);
    let deposit_ix = create_deposit_ix(&mut svm, &payer, mint_x, mint_y, mint_lp, config, vault_x, vault_y);

    let res = send(&mut svm, &[init_ix, deposit_ix], &payer, &[&payer]);
    assert!(res.is_ok());
}

#[test]
pub fn test_withdraw() {
    let (mut svm, payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y) = setup();
    let init_ix = create_initialise_ix(&mut svm, &payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y);
    let deposit_ix = create_deposit_ix(&mut svm, &payer, mint_x, mint_y, mint_lp, config, vault_x, vault_y);
    let withdraw_ix = create_withdraw_ix(&mut svm, &payer, mint_x, mint_y, mint_lp, config, vault_x, vault_y);

    let res = send(&mut svm, &[init_ix, deposit_ix, withdraw_ix], &payer, &[&payer]);
    assert!(res.is_ok());
}

#[test]
pub fn test_swap() {
    let (mut svm, payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y) = setup();
    let init_ix = create_initialise_ix(&mut svm, &payer, mint_x, mint_y, config, mint_lp, vault_x, vault_y);
    let deposit_ix = create_deposit_ix(&mut svm, &payer, mint_x, mint_y, mint_lp, config, vault_x, vault_y);
    let swap_ix = create_swap_ix(&mut svm, &payer, mint_x, mint_y, mint_lp, config, vault_x, vault_y);

    let res = send(&mut svm, &[init_ix, deposit_ix, swap_ix], &payer, &[&payer]);
    assert!(res.is_ok());
}
