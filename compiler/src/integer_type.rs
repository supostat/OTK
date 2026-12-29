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
}
