use anchor_lang::{
    solana_program::{self},
    system_program::{self},
    AccountDeserialize, InstructionData, ToAccountMetas,
};

use solana_program::instruction::Instruction;
use solana_program_test::{tokio, ProgramTest, ProgramTestContext};
use solana_sdk::{
    account::Account,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};


use counter;

pub struct SetUp {
    pub validator: ProgramTest,
    pub counter_pda: Pubkey,
    pub owner: Keypair,
    pub user: Keypair,
}

impl SetUp {
    pub fn new() -> Self {
        // Perbaiki inisialisasi ProgramTest
        let mut validator = ProgramTest::new("counter", counter::ID, None);

        let owner = Keypair::new();
        validator.add_account(
            owner.pubkey(),
            Account {
                lamports: 1_000_000_000,
                ..Account::default()
            },
        );

        let user = Keypair::new();
        validator.add_account(
            user.pubkey(),
            Account {
                lamports: 1_000_000_000,
                ..Account::default()
            },
        );

        let (counter_pda, _) = Pubkey::find_program_address(&[b"counter"], &counter::ID);

        Self {
            validator,
            counter_pda,
            owner,
            user,
        }
    }
}

pub async fn load_and_deserialize<T: AccountDeserialize>(
    ctx: &mut ProgramTestContext,
    address: Pubkey,
) -> T {
    let account = ctx
        .banks_client
        .get_account(address)
        .await
        .unwrap()
        .expect("Account not found");

    T::try_deserialize(&mut account.data.as_slice()).unwrap()
}

#[tokio::test]
pub async fn test_initialize() {
    let setup = SetUp::new();
    let mut ctx = setup.validator.start_with_context().await;

    let init_tx = Instruction {
        program_id: counter::ID,
        accounts: counter::accounts::Initialize {
            signer: setup.owner.pubkey(),
            counter_account: setup.counter_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: counter::instruction::Initialize {}.data(),
    };

    let tx = Transaction::new_signed_with_payer(
        &[init_tx],
        Some(&setup.owner.pubkey()),
        &[&setup.owner],
        ctx.last_blockhash,
    );

    ctx.banks_client.process_transaction(tx).await.unwrap();

    let result: counter::Counter = load_and_deserialize(&mut ctx, setup.counter_pda).await;

    assert_eq!(result.number, 0);
}