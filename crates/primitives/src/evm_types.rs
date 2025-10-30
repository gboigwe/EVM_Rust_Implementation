//! Module define core evm implementation
//! 

use alloy::primitive::{Address};
#[derive(Debug, Clone, Default)]
pub struct Transaction {
    pub from: Address,
    pub to: Address,
    pub value: U256,
    pub gas_limit: U256,
    pub nonce: U256,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct BlockEvn {
    pub number: U256,
    pub timestamp: U256,
    pub gas_limit: U256,
    pub coinbase: Address,
    pub difficulty: U256,
    pub chain_id: U256,
    pub block_hash: U256,
}

#[derive(Debug, Clone, Default)]


pub struct EvmStorage