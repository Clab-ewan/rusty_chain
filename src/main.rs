use crate::{blockchain::Blockchain, proof_of_work::Difficulty, transaction::Transaction};

mod block;
mod blockchain;
mod error;
mod proof_of_work;
mod transaction;
mod utils;
use std::env;

fn main() {
    let file_path: &str = "./cache/blockchain.json";
    let difficulty = &Difficulty::new(4);
    let mut blockchain = match utils::load_blockchain(file_path) {
        Ok(blockchain) => blockchain,
        Err(error_message) => {
            println!("{error_message}, a new blockchain has been created");
            blockchain::Blockchain::new(difficulty)
        }
    };

    let args: Vec<String> = env::args().collect();
    if args.len() < 1 {
        println!("Too few arguments");
    }
    let command: &str = &args[1];

    match command {
        "init" => {
            blockchain = Blockchain::new(difficulty);
            match utils::save_blockchain(&blockchain, file_path) {
                Ok(_) => println!("Blockchain initialized and saved successfully"),
                Err(e) => println!("Failed to save blockchain: {}", e),
            }
        }
        "add-transaction" => {
            if args.len() < 5 {
                println!("Too few arguments for this command");
            }
            let from: [u8; 32] = hex::decode(&args[2])
                .expect("Invalid hex for 'from' address")
                .try_into()
                .expect("'from' address must be exactly 32 bytes");
            let to: [u8; 32] = hex::decode(&args[3])
                .expect("Invalid hex for 'to' address")
                .try_into()
                .expect("'to' address must be exactly 32 bytes");
            let amount: u128 = args[4]
                .parse()
                .expect("Invalid amount - must be a valid u128");
            let tx = Transaction::new(from, to, amount);
            match blockchain.add_transaction(tx) {
                Ok(_) => println!("Transaction added successfully"),
                Err(e) => println!("Failed to add transaction: {}", e),
            }
            match utils::save_blockchain(&blockchain, file_path) {
                Ok(_) => println!("Blockchain successfully saved"),
                Err(e) => println!("Failed to save blockchain: {}", e),
            }
        }
        "mine" => {
            match blockchain.mine_block() {
                Ok(_) => println!("Block mined successfully"),
                Err(e) => println!("Failed to mine block: {}", e),
            }
            match utils::save_blockchain(&blockchain, file_path) {
                Ok(_) => println!("Blockchain successfully saved"),
                Err(e) => println!("Failed to save blockchain: {}", e),
            }
        }
        "balance" => {
            if args.len() < 3 {
                println!("Too few arguments. Usage: cargo run -- balance <address>");
            } else {
                let address_hex = &args[2];
                let address: [u8; 32] = match hex::decode(address_hex) {
                    Ok(bytes) => match bytes.try_into() {
                        Ok(arr) => arr,
                        Err(_) => {
                            println!("Address must be exactly 32 bytes");
                            return;
                        }
                    },
                    Err(_) => {
                        println!("Invalid hex for address");
                        return;
                    }
                };
                let balance = blockchain.calculate_balance(&address);
                println!("Balance for {}: {}", address_hex, balance);
            }
        }
        "chain" => {
            println!("{}", blockchain);
            match utils::save_blockchain(&blockchain, file_path) {
                Ok(_) => println!("Blockchain successfully saved"),
                Err(e) => println!("Failed to save blockchain: {}", e),
            }
        }
        "validate" => {
            println!("The chain is {}", blockchain.is_valid());
            match utils::save_blockchain(&blockchain, file_path) {
                Ok(_) => println!("Blockchain successfully saved"),
                Err(e) => println!("Failed to save blockchain: {}", e),
            }
        }
        _ => {}
    }
}
