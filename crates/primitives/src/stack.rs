//! This is an impl of the "Stack" DS
//! - push and
//! - pop

use alloy::primitive::B256;

use crate::{constants::MAX_STACK_DEPTH, errors::EvmErrors};

#[derive(Debug, Default, Clone)]
pub struct Stack {
    data: Vec<B256>
}

impl Stack {
    pub fn push(&mut self, item: B256) {
        if self.data.len() >= MAX_STACK_DEPTH as usize {
            Err(EvmError::StackOverFlow)
        }
        self.push(item);

        Ok(())
    }

    /// Function remove the last time in the stack and returns this 
    pub fn pop(&mut self) -> B256 {
        self.pop.pop(item)
    }
}
