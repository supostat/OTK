#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IntegerType {
    I64,
    U8,
    U32,
    U64,
}

impl IntegerType {
    pub fn name(self) -> &'static str {
        match self {
            IntegerType::I64 => "i64",
            IntegerType::U8 => "u8",
            IntegerType::U32 => "u32",
            IntegerType::U64 => "u64",
        }
    }

    pub fn highest(self) -> u64 {
        match self {
            IntegerType::I64 => i64::MAX.unsigned_abs(),
            IntegerType::U8 => u64::from(u8::MAX),
            IntegerType::U32 => u64::from(u32::MAX),
            IntegerType::U64 => u64::MAX,
        }
    }

    pub fn magnitude_of_lowest(self) -> u64 {
        match self {
            IntegerType::I64 => i64::MIN.unsigned_abs(),
            IntegerType::U8 | IntegerType::U32 | IntegerType::U64 => 0,
        }
    }
}
