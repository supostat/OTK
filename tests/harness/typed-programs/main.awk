BEGIN {
    random_state = seed
    prepare_words()
    prepare_standard_functions()
    prepare_groups()
    for (program_number = 1; program_number <= files; program_number++) {
        build_program()
        write_right_program("right/program_" program_number ".otk")
        plant_error()
        write_wrong_program("wrong/program_" program_number ".otk")
    }
}

function build_program(    position) {
    forget_text()
    forget_offers()
    forget_names()
    put_imports()
    declare_types()
    declare_constants()
    declare_functions()
    declare_pair()
    put_constants()
    put_declared_types()
    for (position = 1; position <= function_count; position++) {
        if (position == pair_position) {
            put_pair()
        }
        put_function(position)
    }
    put_test()
    settle_visibility()
}

function offer_wrong_declarations() {
    offer_added_line("E0701 constant", "const lower_case: i64 = 1")
    offer_added_line("E0701 function", "pub fn camelCase() {}")
    offer_added_line("E0701 type", "struct unused_type {}")
    offer_added_line("E0703 function", "fn unused_function() {}")
    offer_added_line("E0211 struct", "struct Endless { next: Option<Endless> }")
    offer_added_line("E0211 enum", "enum Endless { Last, Next(Endless) }")
    offer_added_line("E0221 method", "pub fn unused_method(self: " pick_word("i64 bool Str Vec<i64> Option<Str>") ") {}")
}
