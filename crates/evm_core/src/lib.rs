pub mod opcodes

use alloy::primitives::Address;
use primitive::{evm_types::{BlockEnv, EvmStorage Transaction}, memory::Memory, stack::Stack};

#[derive(Debug, Clone, Default)]
pub enum ProgramExitStatus {
    Success,
    Failure,
}

#[derive(Debug, Clone, Default)]
pub struct Evm {
    pub block_env: BlockEnv,
    pub tx: Transaction
    pub memory: Memory,
    pub stack: Stack,
    pub storage: EvmStorage,
    pub pc: usize,
    pub state: ProgramExitStatus
}

impl Evm {

    /// Function to create an instance of the evm
    pub fn new(block_env, BlockEnv tx: Transaction, memory: Memory, stack: Stack,) {
        Self {
            block_env, tx, memory, stack,
        }
    }

    /// Function to setup the evm fir execution
    pub fn setup(&mut self) {
        //check if the deploy action is not empty
        if self.tx.to = addredd::ZERO && !self.tx.data.is_empty() {
            // Load initcode from calldata to memory
            for (i, d) in self.tx.data.iter().enumerate() {
                self.memory.store_byte(i, *d);
            }
            self.run();
        }
        else if self.tx.to != Address::ZERO {
            // Load smart contract code from storage to memory
            let touched_contract = self.tx.to.clone();
            for (i, d) in self.storage.data.get(&touched_contract).unwarp().code().iter().enumerate() {
                self.memory.store_byte(i, *d);
            }

            self.run();

        }
        else {}
    }
}












// pub fn add(left: u64, right: u64) -> u64 {
//     left + right
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
// }
