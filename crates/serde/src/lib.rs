pub trait BiserdeSource {
    type ReaderError: Display;
    fn next_byte(&mut self) -> BiserdeResult<u8, Self::ReaderError>;
    fn next_bytes<const N: usize>(&mut self) -> BiserdeResult<[u8; N], Self::ReaderError>;
    fn next_felt252(&mut self) -> BiserdeResult<Felt, Self::ReaderError>;
    fn next_felt252_bytes(&mut self) -> BiserdeResult<[u8; 32], Self::ReaderError>;
    fn next_bytes31(&mut self) -> BiserdeResult<[u8; 31], Self::ReaderError> {
        let [_, bytes @ ..] = self.next_felt252_bytes()?;
        Ok(bytes)
    }
    fn next_byte_array_bytes(&mut self) -> BiserdeResult<Vec<u8>, Self::ReaderError> {
        let info = self.next_byte()?;
        let pending_size = (info & 0b01111111) as usize;
        let felts = if info >= 128 {
            u32::from_be_bytes(self.next_bytes::<4>()?) as usize
        } else {
            0
        };
        let mut bytes = Vec::with_capacity(felts * 31 + pending_size);
        for _ in 0..felts {
            bytes.extend_from_slice(&self.next_bytes31()?);
        }
        for _ in 0..pending_size {
            bytes.push(self.next_byte()?);
        }
        Ok(bytes)
    }
    fn next_byte_array(&mut self) -> BiserdeResult<ByteArray, Self::ReaderError> {
        self.next_byte_array_bytes().map(ByteArray)
    }
    fn next_bool(&mut self) -> BiserdeResult<bool, Self::ReaderError> {
        match self.next_byte()? {
            0 => Ok(false),
            1 => Ok(true),
            b => Err(BiserdeError::BinaryTag("bool", b)),
        }
    }
    fn next_u8(&mut self) -> BiserdeResult<u8, Self::ReaderError> {
        self.next_byte()
    }
    fn next_u16(&mut self) -> BiserdeResult<u16, Self::ReaderError> {
        self.next_bytes::<2>().map(u16::from_be_bytes)
    }
    fn next_u32(&mut self) -> BiserdeResult<u32, Self::ReaderError> {
        self.next_bytes::<4>().map(u32::from_be_bytes)
    }
    fn next_u64(&mut self) -> BiserdeResult<u64, Self::ReaderError> {
        self.next_bytes::<8>().map(u64::from_be_bytes)
    }
    fn next_u128(&mut self) -> BiserdeResult<u128, Self::ReaderError> {
        self.next_bytes::<16>().map(u128::from_be_bytes)
    }
    fn next_u256(&mut self) -> BiserdeResult<[u8; 32], Self::ReaderError> {
        self.next_bytes::<32>()
    }
    fn next_u512(&mut self) -> BiserdeResult<[u8; 64], Self::ReaderError> {
        self.next_bytes::<64>()
    }
    fn next_i8(&mut self) -> BiserdeResult<i8, Self::ReaderError> {
        self.next_byte().map(|b: u8| b as i8)
    }
    fn next_i16(&mut self) -> BiserdeResult<i16, Self::ReaderError> {
        self.next_bytes::<2>().map(i16::from_be_bytes)
    }
    fn next_i32(&mut self) -> BiserdeResult<i32, Self::ReaderError> {
        self.next_bytes::<4>().map(i32::from_be_bytes)
    }
    fn next_i64(&mut self) -> BiserdeResult<i64, Self::ReaderError> {
        self.next_bytes::<8>().map(i64::from_be_bytes)
    }
    fn next_i128(&mut self) -> BiserdeResult<i128, Self::ReaderError> {
        self.next_bytes::<16>().map(i128::from_be_bytes)
    }
    fn next_eth_address(&mut self) -> BiserdeResult<[u8; 20], Self::ReaderError> {
        self.next_bytes::<20>()
    }
    fn next_option_is_some(&mut self) -> BiserdeResult<bool, Self::ReaderError> {
        self.next_byte().and_then(|b| match b {
            0 => Ok(false),
            1 => Ok(true),
            b => Err(BiserdeError::BinaryTag("Option", b)),
        })
    }
}
