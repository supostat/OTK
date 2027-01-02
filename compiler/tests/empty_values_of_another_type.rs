mod checked_program;
mod otk0_command;
mod source_directory;

use checked_program::assert_check;

#[test]
fn none_and_an_empty_vector_are_reported_where_another_type_is_written() {
    assert_check(
        "empty_values_beside_a_written_type",
        concat!(
            "pub struct Book {\n    title: Str,\n}\n\n",
            "pub fn same(size: i64) -> i64 {\n    return size\n}\n\n",
            "pub fn none_as_a_number() -> i64 {\n    return None\n}\n\n",
            "pub fn vector_as_a_number() -> i64 {\n    return []\n}\n\n",
            "pub fn texts() -> Str {\n    let first: Str = None\n    let second: Str = []\n",
            "    debug(first)\n    return second\n}\n\n",
            "pub fn arguments() -> i64 {\n    debug(same(None))\n    return same([])\n}\n\n",
            "pub fn field() -> Book {\n    return Book { title: None }\n}\n\n",
            "pub fn vector_as_an_option() -> Option<i64> {\n    return []\n}\n\n",
            "pub fn none_as_a_vector() -> Vec<i64> {\n    return None\n}\n\n",
            "pub fn inside_an_option() -> Option<i64> {\n    return Some(None)\n}\n\n",
            "pub fn inside_a_vector(size: i64) -> Vec<i64> {\n    return [size, None]\n}\n\n",
            "pub fn operand(size: i64) -> i64 {\n    return size + None\n}\n\n",
            "pub fn condition() -> i64 {\n    if None {\n        return 1\n    }\n    return 2\n}\n",
        ),
        concat!(
            "main.otk:10:12: error[E0209] type_mismatch: expected `i64`, found `Option<_>`\n",
            "main.otk:14:12: error[E0209] type_mismatch: expected `i64`, found `Vec<_>`\n",
            "main.otk:18:22: error[E0209] type_mismatch: expected `Str`, found `Option<_>`\n",
            "main.otk:19:23: error[E0209] type_mismatch: expected `Str`, found `Vec<_>`\n",
            "main.otk:25:16: error[E0209] type_mismatch: expected `i64`, found `Option<_>`\n",
            "main.otk:26:17: error[E0209] type_mismatch: expected `i64`, found `Vec<_>`\n",
            "main.otk:30:26: error[E0209] type_mismatch: expected `Str`, found `Option<_>`\n",
            "main.otk:34:12: error[E0209] type_mismatch: expected `Option<i64>`, found `Vec<_>`\n",
            "main.otk:38:12: error[E0209] type_mismatch: expected `Vec<i64>`, found `Option<_>`\n",
            "main.otk:42:17: error[E0209] type_mismatch: expected `i64`, found `Option<_>`\n",
            "main.otk:46:19: error[E0209] type_mismatch: expected `i64`, found `Option<_>`\n",
            "main.otk:50:19: error[E0209] type_mismatch: expected `i64`, found `Option<_>`\n",
            "main.otk:54:8: error[E0209] type_mismatch: expected `bool`, found `Option<_>`\n",
        ),
    );
}

#[test]
fn none_and_an_empty_vector_are_reported_beside_a_value_of_another_type() {
    assert_check(
        "empty_values_beside_another_value",
        concat!(
            "pub fn show(size: i64) {\n    debug([[size], None])\n",
            "    debug([Some(size), []])\n    debug([size, None])\n}\n",
        ),
        concat!(
            "main.otk:2:20: error[E0209] type_mismatch: ",
            "expected `Vec<i64>`, found `Option<_>`; the type comes from the value at 2:12\n",
            "main.otk:3:24: error[E0209] type_mismatch: ",
            "expected `Option<i64>`, found `Vec<_>`; the type comes from the value at 3:12\n",
            "main.otk:4:18: error[E0209] type_mismatch: ",
            "expected `i64`, found `Option<_>`; the type comes from the value at 4:12\n",
        ),
    );
}

#[test]
fn an_error_inside_a_value_of_another_type_stays_the_only_one() {
    assert_check(
        "errors_inside_values_of_another_type",
        concat!(
            "pub fn unknown_in_a_vector() -> i64 {\n    return [missing]\n}\n\n",
            "pub fn unknown_in_an_option() -> i64 {\n    return Some(missing)\n}\n\n",
            "pub fn none_in_a_vector() -> i64 {\n    return [None]\n}\n\n",
            "pub fn vector_in_an_option() -> i64 {\n    return Some([])\n}\n",
        ),
        concat!(
            "main.otk:2:13: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:6:17: error[E0205] unknown_name: there is no name `missing` here\n",
            "main.otk:10:13: error[E0212] type_not_inferred: nothing gives the type of this `None`: ",
            "write it, as in `let size: Option<i64> = None`\n",
            "main.otk:14:17: error[E0212] type_not_inferred: nothing gives the type of this empty vector: ",
            "write it, as in `let names: Vec<Str> = []`\n",
        ),
    );
}
