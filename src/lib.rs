mod instructions;
use borsh::{BorshDeserialize, BorshSerialize};
use borsh_derive;

use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
};

use std::io;
use crate::instructions::{CounterInstructions, UpdateArgs};

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct CounterAccount {
    pub counter: u32,
}



entrypoint!(process_instruction);

fn process_instruction (
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instructions_data: &[u8],
) -> ProgramResult {

    msg!("Start instruction ");

    let instruction: CounterInstructions = CounterInstructions::unpack(instructions_data)?;

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    let mut counter_account = CounterAccount::try_from_slice(&account.data.borrow())?;


    match instruction {
        CounterInstructions::Increment(args) => {
            counter_account.counter += args.value;
        },
        CounterInstructions::Decrement(args) => {
            counter_account.counter -= args.value;
        },
        CounterInstructions::Update(args) => {
            counter_account.counter = args.value;
        },
        CounterInstructions::Reset => {
            counter_account.counter = 0;
        },
    }

    counter_account.serialize(&mut &mut account.data.borrow_mut()[..])?;

    Ok(())
}


#[cfg(test)]
mod test {
    use super::*;
    use solana_program::{clock::Epoch,};
    use solana_program_test::tokio::io::{self, stdin};
    use std::mem;

    #[test]
    pub fn test_counter() {
        let program_id: Pubkey = Pubkey::default();
        let key: Pubkey = Pubkey::default();
        let mut lamports = 0;
        let mut data = vec![0; mem::size_of::<u32>()];
        let owner = Pubkey::default();

        let account = AccountInfo::new(&key, false, true, &mut lamports, &mut data, &owner, false, Epoch::default());

        let accounts = vec![account];

        let mut increment_instruction_data: Vec<u8> = vec![0];
        let mut decrement_instruction_data: Vec<u8> = vec![1];
        let mut update_instruction_data: Vec<u8> = vec![2];
        let reset_instruction_data: Vec<u8> = vec![3];

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");

        let input_data: u32 = input.trim().parse().unwrap();
        increment_instruction_data.extend_from_slice(&input_data.to_le_bytes());

        process_instruction(&program_id, &accounts, &increment_instruction_data).unwrap();

        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow()).unwrap().counter,
            input_data,
        );

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");

        let input_data2: u32 = input.trim().parse().unwrap();
        decrement_instruction_data.extend_from_slice(&input_data2.to_le_bytes());

        process_instruction(&program_id, &accounts, &decrement_instruction_data).unwrap();

        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow()).unwrap().counter,
            input_data - input_data2,
        );

        let update_value = 10u32;
        update_instruction_data.extend_from_slice(&update_value.to_le_bytes());

        process_instruction(&program_id, &accounts, &update_instruction_data).unwrap();

        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow()).unwrap().counter,
            10,
        );

        process_instruction(&program_id, &accounts, &reset_instruction_data).unwrap();

        assert_eq!(
            CounterAccount::try_from_slice(&accounts[0].data.borrow()).unwrap().counter,
            0,
        );
    }
}