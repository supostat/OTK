use crate::built_in_type::BuiltInType;
use crate::integer_type::IntegerType;
use crate::syntax::passing_mode::PassingMode;
use crate::types::built_in_function::BuiltInFunction;
use crate::types::built_in_operation::BuiltInOperation;
use crate::types::built_in_parameter::BuiltInParameter;
use crate::types::operation_condition::OperationCondition;
use crate::types::type_form::TypeForm;

pub const TEXT_OPERATIONS: [BuiltInOperation; 16] = [
    BuiltInOperation {
        receiver: None,
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "new",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "len",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "slice",
            parameters: &[
                BuiltInParameter::read_only("from", TypeForm::Integer(IntegerType::I64)),
                BuiltInParameter::read_only("to", TypeForm::Integer(IntegerType::I64)),
            ],
            result: Some(TypeForm::Text),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "find",
            parameters: &[BuiltInParameter::read_only("needle", TypeForm::Text)],
            result: Some(TypeForm::Option(&TypeForm::Integer(IntegerType::I64))),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "starts_with",
            parameters: &[BuiltInParameter::read_only("prefix", TypeForm::Text)],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "ends_with",
            parameters: &[BuiltInParameter::read_only("suffix", TypeForm::Text)],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "trim",
            parameters: &[],
            result: Some(TypeForm::Text),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "split",
            parameters: &[BuiltInParameter::read_only("separator", TypeForm::Text)],
            result: Some(TypeForm::Vector(&TypeForm::Text)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "lines",
            parameters: &[],
            result: Some(TypeForm::Vector(&TypeForm::Text)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "parse_i64",
            parameters: &[],
            result: Some(TypeForm::Option(&TypeForm::Integer(IntegerType::I64))),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "parse_u32",
            parameters: &[],
            result: Some(TypeForm::Option(&TypeForm::Integer(IntegerType::U32))),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "push_str",
            parameters: &[BuiltInParameter::read_only("text", TypeForm::Text)],
            result: None,
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "push_byte",
            parameters: &[BuiltInParameter::read_only(
                "byte",
                TypeForm::Integer(IntegerType::U8),
            )],
            result: None,
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "clone",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "hash",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::U64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: None,
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "from_bytes",
            parameters: &[BuiltInParameter::moved(
                "bytes",
                TypeForm::Vector(&TypeForm::Integer(IntegerType::U8)),
            )],
            result: Some(TypeForm::Option(&TypeForm::Text)),
            fails: &[],
        },
    },
];

pub const VECTOR_OPERATIONS: [BuiltInOperation; 7] = [
    BuiltInOperation {
        receiver: None,
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "new",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "len",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "is_empty",
            parameters: &[],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "push",
            parameters: &[BuiltInParameter::moved("item", TypeForm::Argument(0))],
            result: None,
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "pop",
            parameters: &[],
            result: Some(TypeForm::Option(&TypeForm::Argument(0))),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::ClonableParts,
        function: BuiltInFunction {
            name: "clone",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::SortableElement,
        function: BuiltInFunction {
            name: "sort",
            parameters: &[],
            result: None,
            fails: &[],
        },
    },
];

pub const MAP_OPERATIONS: [BuiltInOperation; 5] = [
    BuiltInOperation {
        receiver: None,
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "new",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "len",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "has",
            parameters: &[BuiltInParameter::read_only("key", TypeForm::Argument(0))],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "insert",
            parameters: &[
                BuiltInParameter::moved("key", TypeForm::Argument(0)),
                BuiltInParameter::moved("value", TypeForm::Argument(1)),
            ],
            result: None,
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::CopyableValue,
        function: BuiltInFunction {
            name: "get",
            parameters: &[BuiltInParameter::read_only("key", TypeForm::Argument(0))],
            result: Some(TypeForm::Option(&TypeForm::Argument(1))),
            fails: &[],
        },
    },
];

pub const POOL_OPERATIONS: [BuiltInOperation; 3] = [
    BuiltInOperation {
        receiver: None,
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "new",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "len",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::Mutable),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "add",
            parameters: &[BuiltInParameter::moved("item", TypeForm::Argument(0))],
            result: Some(TypeForm::Identifier(&TypeForm::Argument(0))),
            fails: &[],
        },
    },
];

pub const OPTION_OPERATIONS: [BuiltInOperation; 4] = [
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "is_some",
            parameters: &[],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "is_none",
            parameters: &[],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "unwrap",
            parameters: &[],
            result: Some(TypeForm::Argument(0)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::ClonableParts,
        function: BuiltInFunction {
            name: "clone",
            parameters: &[],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
];

pub const USER_TYPE_OPERATIONS: [BuiltInOperation; 1] = [BuiltInOperation {
    receiver: Some(PassingMode::ReadOnly),
    condition: OperationCondition::ClonableParts,
    function: BuiltInFunction {
        name: "clone",
        parameters: &[],
        result: Some(TypeForm::Receiver),
        fails: &[],
    },
}];

pub const TRY_OPERATIONS: [BuiltInOperation; 3] = [
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "is_ok",
            parameters: &[],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "is_err",
            parameters: &[],
            result: Some(TypeForm::Boolean),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "unwrap",
            parameters: &[],
            result: Some(TypeForm::Argument(0)),
            fails: &[],
        },
    },
];

pub const INTEGER_OPERATIONS: [BuiltInOperation; 5] = [
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "to_i64",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "to_u64",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::U64)),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "wrapping_add",
            parameters: &[BuiltInParameter::read_only("other", TypeForm::Receiver)],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "wrapping_sub",
            parameters: &[BuiltInParameter::read_only("other", TypeForm::Receiver)],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
    BuiltInOperation {
        receiver: Some(PassingMode::ReadOnly),
        condition: OperationCondition::Always,
        function: BuiltInFunction {
            name: "wrapping_mul",
            parameters: &[BuiltInParameter::read_only("other", TypeForm::Receiver)],
            result: Some(TypeForm::Receiver),
            fails: &[],
        },
    },
];

pub const NARROW_INTEGER_OPERATIONS: [BuiltInOperation; 1] = [BuiltInOperation {
    receiver: None,
    condition: OperationCondition::IntegerArgument,
    function: BuiltInFunction {
        name: "from",
        parameters: &[BuiltInParameter::read_only("value", TypeForm::Argument(0))],
        result: Some(TypeForm::Option(&TypeForm::Receiver)),
        fails: &[],
    },
}];

pub fn operation_tables(built_in_type: BuiltInType) -> &'static [&'static [BuiltInOperation]] {
    match built_in_type {
        BuiltInType::Text => &[&TEXT_OPERATIONS],
        BuiltInType::Vector => &[&VECTOR_OPERATIONS],
        BuiltInType::Map => &[&MAP_OPERATIONS],
        BuiltInType::Pool => &[&POOL_OPERATIONS],
        BuiltInType::Option => &[&OPTION_OPERATIONS],
        BuiltInType::Integer(IntegerType::U8 | IntegerType::U32) => {
            &[&INTEGER_OPERATIONS, &NARROW_INTEGER_OPERATIONS]
        }
        BuiltInType::Integer(IntegerType::I64 | IntegerType::U64) => &[&INTEGER_OPERATIONS],
        BuiltInType::Float | BuiltInType::Boolean | BuiltInType::Identifier => &[],
    }
}

pub fn operation_of_type(
    built_in_type: BuiltInType,
    name: &str,
) -> Option<&'static BuiltInOperation> {
    let mut found = None;
    for table in operation_tables(built_in_type) {
        found = found.or(operation_named(table, name));
    }
    found
}

pub fn operation_named(
    table: &'static [BuiltInOperation],
    name: &str,
) -> Option<&'static BuiltInOperation> {
    let mut found = None;
    for operation in table {
        if operation.function.name == name {
            found = Some(operation);
        }
    }
    found
}
