use crate::effects::effect::Effect;
use crate::integer_type::IntegerType;
use crate::modules::standard_type::StandardType;
use crate::modules::standard_variant::StandardVariant;
use crate::types::built_in_function::BuiltInFunction;
use crate::types::built_in_parameter::BuiltInParameter;
use crate::types::callee::Callee;
use crate::types::type_form::TypeForm;

pub struct StandardModule {
    pub name: &'static str,
    pub effect: Option<Effect>,
    pub types: &'static [StandardType],
    pub functions: &'static [BuiltInFunction],
}

impl StandardModule {
    pub fn callee(&self) -> Callee {
        match self.effect {
            Some(effect) => Callee::WithEffect(effect),
            None => Callee::WithoutBody,
        }
    }

    pub fn type_named(&self, name: &str) -> Option<&'static StandardType> {
        let mut found = None;
        for standard_type in self.types {
            if standard_type.name == name {
                found = Some(standard_type);
            }
        }
        found
    }

    pub fn function_named(&self, name: &str) -> Option<&'static BuiltInFunction> {
        let mut found = None;
        for function in self.functions {
            if function.name == name {
                found = Some(function);
            }
        }
        found
    }
}

const FILE_ERROR: StandardType = StandardType {
    name: "FsError",
    variants: &[
        StandardVariant {
            name: "NotFound",
            payload: &[TypeForm::Text],
        },
        StandardVariant {
            name: "Denied",
            payload: &[TypeForm::Text],
        },
        StandardVariant {
            name: "Other",
            payload: &[TypeForm::Text],
        },
    ],
};

const PROCESS_ERROR: StandardType = StandardType {
    name: "ProcError",
    variants: &[
        StandardVariant {
            name: "NotFound",
            payload: &[TypeForm::Text],
        },
        StandardVariant {
            name: "Other",
            payload: &[TypeForm::Text],
        },
    ],
};

pub const STANDARD_MODULES: [StandardModule; 7] = [
    StandardModule {
        name: "std.env",
        effect: Some(Effect::Env),
        types: &[],
        functions: &[
            BuiltInFunction {
                name: "args",
                parameters: &[],
                result: Some(TypeForm::Vector(&TypeForm::Text)),
                fails: &[],
            },
            BuiltInFunction {
                name: "get",
                parameters: &[BuiltInParameter::read_only("name", TypeForm::Text)],
                result: Some(TypeForm::Option(&TypeForm::Text)),
                fails: &[],
            },
        ],
    },
    StandardModule {
        name: "std.fs",
        effect: Some(Effect::Fs),
        types: &[FILE_ERROR],
        functions: &[
            BuiltInFunction {
                name: "read_text",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: Some(TypeForm::Text),
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
            BuiltInFunction {
                name: "read_bytes",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: Some(TypeForm::Vector(&TypeForm::Integer(IntegerType::U8))),
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
            BuiltInFunction {
                name: "write_text",
                parameters: &[
                    BuiltInParameter::read_only("path", TypeForm::Text),
                    BuiltInParameter::read_only("text", TypeForm::Text),
                ],
                result: None,
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
            BuiltInFunction {
                name: "append_text",
                parameters: &[
                    BuiltInParameter::read_only("path", TypeForm::Text),
                    BuiltInParameter::read_only("text", TypeForm::Text),
                ],
                result: None,
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
            BuiltInFunction {
                name: "remove",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: None,
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
            BuiltInFunction {
                name: "exists",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: Some(TypeForm::Boolean),
                fails: &[],
            },
            BuiltInFunction {
                name: "is_dir",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: Some(TypeForm::Boolean),
                fails: &[],
            },
            BuiltInFunction {
                name: "list_dir",
                parameters: &[BuiltInParameter::read_only("path", TypeForm::Text)],
                result: Some(TypeForm::Vector(&TypeForm::Text)),
                fails: &[TypeForm::Standard(&FILE_ERROR)],
            },
        ],
    },
    StandardModule {
        name: "std.io",
        effect: Some(Effect::Io),
        types: &[],
        functions: &[
            BuiltInFunction {
                name: "print",
                parameters: &[BuiltInParameter::read_only("text", TypeForm::Text)],
                result: None,
                fails: &[],
            },
            BuiltInFunction {
                name: "println",
                parameters: &[BuiltInParameter::read_only("text", TypeForm::Text)],
                result: None,
                fails: &[],
            },
            BuiltInFunction {
                name: "eprintln",
                parameters: &[BuiltInParameter::read_only("text", TypeForm::Text)],
                result: None,
                fails: &[],
            },
            BuiltInFunction {
                name: "read_all",
                parameters: &[],
                result: Some(TypeForm::Text),
                fails: &[],
            },
        ],
    },
    StandardModule {
        name: "std.mem",
        effect: None,
        types: &[],
        functions: &[BuiltInFunction {
            name: "replace",
            parameters: &[
                BuiltInParameter::mutable("slot", TypeForm::Argument(0)),
                BuiltInParameter::moved("value", TypeForm::Argument(0)),
            ],
            result: Some(TypeForm::Argument(0)),
            fails: &[],
        }],
    },
    StandardModule {
        name: "std.proc",
        effect: Some(Effect::Proc),
        types: &[PROCESS_ERROR],
        functions: &[
            BuiltInFunction {
                name: "run",
                parameters: &[
                    BuiltInParameter::read_only("program", TypeForm::Text),
                    BuiltInParameter::read_only("args", TypeForm::Vector(&TypeForm::Text)),
                ],
                result: Some(TypeForm::Integer(IntegerType::I64)),
                fails: &[TypeForm::Standard(&PROCESS_ERROR)],
            },
            BuiltInFunction {
                name: "exit",
                parameters: &[BuiltInParameter::read_only(
                    "code",
                    TypeForm::Integer(IntegerType::I64),
                )],
                result: None,
                fails: &[],
            },
        ],
    },
    StandardModule {
        name: "std.rand",
        effect: Some(Effect::Rand),
        types: &[],
        functions: &[BuiltInFunction {
            name: "next_u64",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::U64)),
            fails: &[],
        }],
    },
    StandardModule {
        name: "std.time",
        effect: Some(Effect::Time),
        types: &[],
        functions: &[BuiltInFunction {
            name: "now_ms",
            parameters: &[],
            result: Some(TypeForm::Integer(IntegerType::I64)),
            fails: &[],
        }],
    },
];

pub fn standard_module(name: &str) -> Option<&'static StandardModule> {
    let mut found = None;
    for module in &STANDARD_MODULES {
        if module.name == name {
            found = Some(module);
        }
    }
    found
}
