use crate::integer_type::IntegerType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuiltInType {
    Integer(IntegerType),
    Float,
    Boolean,
    Text,
    Vector,
    Map,
    Pool,
    Identifier,
    Option,
}

impl BuiltInType {
    pub const ALL: [BuiltInType; 12] = [
        BuiltInType::Integer(IntegerType::I64),
        BuiltInType::Integer(IntegerType::U8),
        BuiltInType::Integer(IntegerType::U32),
        BuiltInType::Integer(IntegerType::U64),
        BuiltInType::Float,
        BuiltInType::Boolean,
        BuiltInType::Text,
        BuiltInType::Vector,
        BuiltInType::Map,
        BuiltInType::Pool,
        BuiltInType::Identifier,
        BuiltInType::Option,
    ];

    pub fn of_name(name: &str) -> Option<BuiltInType> {
        let mut found = None;
        for built_in_type in BuiltInType::ALL {
            if built_in_type.name() == name {
                found = Some(built_in_type);
            }
        }
        found
    }

    pub fn name(self) -> &'static str {
        match self {
            BuiltInType::Integer(integer) => integer.name(),
            BuiltInType::Float => "f64",
            BuiltInType::Boolean => "bool",
            BuiltInType::Text => "Str",
            BuiltInType::Vector => "Vec",
            BuiltInType::Map => "Map",
            BuiltInType::Pool => "Pool",
            BuiltInType::Identifier => "Id",
            BuiltInType::Option => "Option",
        }
    }

    pub fn parameter_names(self) -> &'static [&'static str] {
        match self {
            BuiltInType::Integer(_)
            | BuiltInType::Float
            | BuiltInType::Boolean
            | BuiltInType::Text => &[],
            BuiltInType::Vector
            | BuiltInType::Pool
            | BuiltInType::Identifier
            | BuiltInType::Option => &["T"],
            BuiltInType::Map => &["K", "V"],
        }
    }

    pub fn is_primitive(self) -> bool {
        matches!(
            self,
            BuiltInType::Integer(_) | BuiltInType::Float | BuiltInType::Boolean
        )
    }
}

pub fn is_built_in_generic_type(name: &str) -> bool {
    match BuiltInType::of_name(name) {
        Some(built_in_type) => !built_in_type.parameter_names().is_empty(),
        None => false,
    }
}
