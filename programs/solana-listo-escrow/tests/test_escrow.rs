use {
    anchor_lang::{
        solana_program::{instruction::Instruction, pubkey::Pubkey, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_initialize_confirm_release() {
    let program_id = solana_listo_escrow::id();
    let seller = Keypair::new();
    let buyer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/solana_listo_escrow.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&seller.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&buyer.pubkey(), 1_000_000_000).unwrap();

    let (escrow_pda, _bump) = Pubkey::find_program_address(
        &[b"escrow", seller.pubkey().as_ref(), buyer.pubkey().as_ref()],
        &program_id,
    );

    let initialize_ix = Instruction::new_with_bytes(
        program_id,
        &solana_listo_escrow::instruction::Initialize { amount: 1_000_000 }.data(),
        solana_listo_escrow::accounts::Initialize {
            escrow: escrow_pda,
            seller: seller.pubkey(),
            buyer: buyer.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let init_blockhash = svm.latest_blockhash();
    let init_msg =
        Message::new_with_blockhash(&[initialize_ix], Some(&seller.pubkey()), &init_blockhash);
    let init_tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(init_msg), &[&seller]).unwrap();
    svm.send_transaction(init_tx).unwrap();

    let escrow_account = svm.get_account(&escrow_pda).unwrap();
    let mut data = escrow_account.data.as_slice();
    let escrow = solana_listo_escrow::Escrow::try_deserialize(&mut data).unwrap();
    assert_eq!(escrow.seller, seller.pubkey());
    assert_eq!(escrow.buyer, buyer.pubkey());
    assert_eq!(escrow.amount, 1_000_000);
    assert_eq!(escrow.status, solana_listo_escrow::EscrowStatus::Pending);

    let confirm_ix = Instruction::new_with_bytes(
        program_id,
        &solana_listo_escrow::instruction::ConfirmDelivery {}.data(),
        solana_listo_escrow::accounts::ConfirmDelivery {
            escrow: escrow_pda,
            buyer: buyer.pubkey(),
            seller: seller.pubkey(),
        }
        .to_account_metas(None),
    );

    let confirm_blockhash = svm.latest_blockhash();
    let confirm_msg =
        Message::new_with_blockhash(&[confirm_ix], Some(&buyer.pubkey()), &confirm_blockhash);
    let confirm_tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(confirm_msg), &[&buyer]).unwrap();
    svm.send_transaction(confirm_tx).unwrap();

    let escrow_after_confirm = svm.get_account(&escrow_pda).unwrap();
    let mut data = escrow_after_confirm.data.as_slice();
    let escrow = solana_listo_escrow::Escrow::try_deserialize(&mut data).unwrap();
    assert_eq!(escrow.status, solana_listo_escrow::EscrowStatus::Delivered);

    let release_ix = Instruction::new_with_bytes(
        program_id,
        &solana_listo_escrow::instruction::Release {}.data(),
        solana_listo_escrow::accounts::Release {
            escrow: escrow_pda,
            seller: seller.pubkey(),
            buyer: buyer.pubkey(),
        }
        .to_account_metas(None),
    );

    let release_blockhash = svm.latest_blockhash();
    let release_msg =
        Message::new_with_blockhash(&[release_ix], Some(&seller.pubkey()), &release_blockhash);
    let release_tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(release_msg), &[&seller]).unwrap();
    svm.send_transaction(release_tx).unwrap();

    let escrow_after_release = svm.get_account(&escrow_pda).unwrap();
    let mut data = escrow_after_release.data.as_slice();
    let escrow = solana_listo_escrow::Escrow::try_deserialize(&mut data).unwrap();
    assert_eq!(escrow.status, solana_listo_escrow::EscrowStatus::Released);
}
