use otk0::built_in_type::BuiltInType;
use otk0::effects::effect::Effect;
use otk0::modules::standard_module::STANDARD_MODULES;
use otk0::syntax::passing_mode::PassingMode;
use otk0::types::built_in_function::BuiltInFunction;
use otk0::types::built_in_functions::BUILT_IN_FUNCTIONS;
use otk0::types::built_in_operation::BuiltInOperation;
use otk0::types::built_in_operations::{TRY_OPERATIONS, operation_tables};
use otk0::types::operation_condition::OperationCondition;
use otk0::types::type_form::TypeForm;

fn form_text(form: TypeForm, receiver: &str, arguments: &[&str]) -> String {
    match form {
        TypeForm::Integer(integer) => String::from(integer.name()),
        TypeForm::Boolean => String::from("bool"),
        TypeForm::Text => String::from("Str"),
        TypeForm::Receiver => String::from(receiver),
        TypeForm::Argument(index) => String::from(arguments[index]),
        TypeForm::Vector(element) => format!("Vec<{}>", form_text(*element, receiver, arguments)),
        TypeForm::Identifier(element) => {
            format!("Id<{}>", form_text(*element, receiver, arguments))
        }
        TypeForm::Option(element) => {
            format!("Option<{}>", form_text(*element, receiver, arguments))
        }
        TypeForm::Standard(standard) => String::from(standard.name),
    }
}

fn with_mode(mode: PassingMode, text: &str) -> String {
    match mode.keyword() {
        Some(keyword) => format!("{keyword} {text}"),
        None => String::from(text),
    }
}

fn signature(
    function: &BuiltInFunction,
    receiver_mode: Option<PassingMode>,
    receiver: &str,
    arguments: &[&str],
) -> String {
    let mut parameters = Vec::new();
    if let Some(mode) = receiver_mode {
        parameters.push(with_mode(mode, "self"));
    }
    for parameter in function.parameters {
        let form = form_text(parameter.form, receiver, arguments);
        parameters.push(with_mode(
            parameter.mode,
            &format!("{}: {form}", parameter.name),
        ));
    }
    let mut text = format!("{}({})", function.name, parameters.join(", "));
    if let Some(result) = function.result {
        text.push_str(&format!(" -> {}", form_text(result, receiver, arguments)));
    }
    for error in function.fails {
        text.push_str(&format!(
            " fails {}",
            form_text(*error, receiver, arguments)
        ));
    }
    text
}

fn operation_text(operation: &BuiltInOperation, receiver: &str, arguments: &[&str]) -> String {
    let text = signature(&operation.function, operation.receiver, receiver, arguments);
    match operation.condition {
        OperationCondition::Always => text,
        OperationCondition::IntegerArgument => format!("{text} for an integer {}", arguments[0]),
        OperationCondition::SortableElement => {
            format!("{text} for an integer or Str {}", arguments[0])
        }
        OperationCondition::CopyableValue => format!("{text} for a copyable {}", arguments[1]),
        OperationCondition::ClonableParts => format!("{text} for a clonable {}", arguments[0]),
    }
}

#[track_caller]
fn assert_operations(built_in_type: BuiltInType, receiver: &str, expected: &[&str]) {
    let mut arguments = built_in_type.parameter_names();
    if arguments.is_empty() {
        arguments = &["X"];
    }
    let mut found = Vec::new();
    for table in operation_tables(built_in_type) {
        for operation in *table {
            found.push(operation_text(operation, receiver, arguments));
        }
    }
    assert_eq!(found, expected);
}

fn built_in(name: &str) -> BuiltInType {
    BuiltInType::of_name(name).expect("the type is built in")
}

#[test]
fn operations_of_strings() {
    assert_operations(
        built_in("Str"),
        "Str",
        &[
            "new() -> Str",
            "len(self) -> i64",
            "slice(self, from: i64, to: i64) -> Str",
            "find(self, needle: Str) -> Option<i64>",
            "starts_with(self, prefix: Str) -> bool",
            "ends_with(self, suffix: Str) -> bool",
            "trim(self) -> Str",
            "split(self, separator: Str) -> Vec<Str>",
            "lines(self) -> Vec<Str>",
            "parse_i64(self) -> Option<i64>",
            "parse_u32(self) -> Option<u32>",
            "push_str(mut self, text: Str)",
            "push_byte(mut self, byte: u8)",
            "clone(self) -> Str",
            "hash(self) -> u64",
            "from_bytes(move bytes: Vec<u8>) -> Option<Str>",
        ],
    );
}

#[test]
fn operations_of_collections_and_options() {
    assert_operations(
        built_in("Vec"),
        "Vec<T>",
        &[
            "new() -> Vec<T>",
            "len(self) -> i64",
            "is_empty(self) -> bool",
            "push(mut self, move item: T)",
            "pop(mut self) -> Option<T>",
            "clone(self) -> Vec<T> for a clonable T",
            "sort(mut self) for an integer or Str T",
        ],
    );
    assert_operations(
        built_in("Map"),
        "Map<K, V>",
        &[
            "new() -> Map<K, V>",
            "len(self) -> i64",
            "has(self, key: K) -> bool",
            "insert(mut self, move key: K, move value: V)",
            "get(self, key: K) -> Option<V> for a copyable V",
        ],
    );
    assert_operations(
        built_in("Pool"),
        "Pool<T>",
        &[
            "new() -> Pool<T>",
            "len(self) -> i64",
            "add(mut self, move item: T) -> Id<T>",
        ],
    );
    assert_operations(
        built_in("Option"),
        "Option<T>",
        &[
            "is_some(self) -> bool",
            "is_none(self) -> bool",
            "unwrap(self) -> T",
            "clone(self) -> Option<T> for a clonable T",
        ],
    );
}

#[test]
fn operations_of_numbers() {
    let of_every_integer = [
        "to_i64(self) -> i64",
        "to_u64(self) -> u64",
        "wrapping_add(self, other: N) -> N",
        "wrapping_sub(self, other: N) -> N",
        "wrapping_mul(self, other: N) -> N",
    ];
    let mut of_narrow_integers = of_every_integer.to_vec();
    of_narrow_integers.push("from(value: X) -> Option<N> for an integer X");
    assert_operations(built_in("i64"), "N", &of_every_integer);
    assert_operations(built_in("u64"), "N", &of_every_integer);
    assert_operations(built_in("u8"), "N", &of_narrow_integers);
    assert_operations(built_in("u32"), "N", &of_narrow_integers);
    assert_operations(built_in("f64"), "f64", &[]);
}

#[test]
fn types_without_operations() {
    assert_operations(built_in("bool"), "bool", &[]);
    assert_operations(built_in("Id"), "Id<T>", &[]);
}

#[test]
fn operations_of_the_result_of_try() {
    let mut found = Vec::new();
    for operation in &TRY_OPERATIONS {
        found.push(operation_text(operation, "try", &["T"]));
    }
    assert_eq!(
        found,
        [
            "is_ok(self) -> bool",
            "is_err(self) -> bool",
            "unwrap(self) -> T",
        ]
    );
}

#[test]
fn functions_that_need_no_import() {
    let mut found = Vec::new();
    for function in &BUILT_IN_FUNCTIONS {
        found.push(signature(function, None, "", &["T"]));
    }
    assert_eq!(found, ["panic(message: Str)", "debug(value: T)"]);
}

#[test]
fn functions_of_the_standard_library() {
    let mut found = Vec::new();
    for module in &STANDARD_MODULES {
        for function in module.functions {
            let signature = signature(function, None, "", &["T"]);
            found.push(format!("{}.{signature}", module.name));
        }
    }
    assert_eq!(
        found,
        [
            "std.env.args() -> Vec<Str>",
            "std.env.get(name: Str) -> Option<Str>",
            "std.fs.read_text(path: Str) -> Str fails FsError",
            "std.fs.read_bytes(path: Str) -> Vec<u8> fails FsError",
            "std.fs.write_text(path: Str, text: Str) fails FsError",
            "std.fs.append_text(path: Str, text: Str) fails FsError",
            "std.fs.remove(path: Str) fails FsError",
            "std.fs.exists(path: Str) -> bool",
            "std.fs.is_dir(path: Str) -> bool",
            "std.fs.list_dir(path: Str) -> Vec<Str> fails FsError",
            "std.io.print(text: Str)",
            "std.io.println(text: Str)",
            "std.io.eprintln(text: Str)",
            "std.io.read_all() -> Str",
            "std.mem.replace(mut slot: T, move value: T) -> T",
            "std.proc.run(program: Str, args: Vec<Str>) -> i64 fails ProcError",
            "std.proc.exit(code: i64)",
            "std.rand.next_u64() -> u64",
            "std.time.now_ms() -> i64",
        ]
    );
}

#[test]
fn effects_of_the_standard_library() {
    let mut found = Vec::new();
    for module in &STANDARD_MODULES {
        found.push((module.name, module.effect.map(Effect::name)));
    }
    assert_eq!(
        found,
        [
            ("std.env", Some("env")),
            ("std.fs", Some("fs")),
            ("std.io", Some("io")),
            ("std.mem", None),
            ("std.proc", Some("proc")),
            ("std.rand", Some("rand")),
            ("std.time", Some("time")),
        ]
    );
}

#[test]
fn types_of_the_standard_library() {
    let mut found = Vec::new();
    for module in &STANDARD_MODULES {
        for standard in module.types {
            for variant in standard.variants {
                let mut payload = Vec::new();
                for form in variant.payload {
                    payload.push(form_text(*form, standard.name, &[]));
                }
                found.push(format!(
                    "{}.{}.{}({})",
                    module.name,
                    standard.name,
                    variant.name,
                    payload.join(", ")
                ));
            }
        }
    }
    assert_eq!(
        found,
        [
            "std.fs.FsError.NotFound(Str)",
            "std.fs.FsError.Denied(Str)",
            "std.fs.FsError.Other(Str)",
            "std.proc.ProcError.NotFound(Str)",
            "std.proc.ProcError.Other(Str)",
        ]
    );
}
