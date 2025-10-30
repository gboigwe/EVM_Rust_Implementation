//! This is an impl of the 'Memory' DS


#[derive(Debug, Default, Clone)]
pub struct Memory {
    data: Vec<u8>,
}


impl Memory {
    /// Create a new memory instance.
    pub fn new() -> Self {
        Memory {
            data: Vec::new()
        }
    }

    /// Create new memory instance with data
    pub fn new_with_data(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// Store 32bytes (word) to memory given an offset
    pub fn store_word(&mut self, offset: usize, word: U256) -> Self {
        let word_as_bytes = word.to_be_bytes<32>(); // converts U256 to bytes
        self.data[offset..offset + 32].copy_from_slice(&word_as_bytes); //copies bytes to memory
    }

    // Load 32bytes (word) from memory given an offset
    pub fn load_word(&self, offset: usize) -> U256 {
        let word_as_bytes = &self.data[offset..offset + 32];
        U256::from_be_bytes::<32>(word_as_bytes)
    }

    /// Function store a single bytes to memory given an offset
    pub fn store_byte(&mut self, offset: usize, byte: u8) {
        self.data[offset] = byte;
    }

    /// Function reads a single bytes to memory given an offset
    pub fn load_byte(&self, offset: usize) -> u8 {
        self.data[offset]
    }
}

// 1. Store Word: Store 32bytes to memory
// 2. Load word: Given an offset, read 32bytes
// 3. store byte: Store a single byte to memory
// 4. load byte: Given an offset, read a single byte
