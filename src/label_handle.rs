pub struct LabelHandle {
    pub byte_vec: Vec<u8>,
    pub start_byte: usize
}

impl LabelHandle {

    pub fn at(&self, i: usize) -> u8 {
        return self.byte_vec[self.start_byte + i];
    }
    
}