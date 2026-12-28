BEGIN {
    random_state = seed
    prepare_words()
    prepare_literals()
    prepare_operators()
    for (program_number = 1; program_number <= files; program_number++) {
        build_program()
        write_program("program_" program_number ".otk")
    }
}

function build_program(    count, position) {
    token_count = 0
    line_start = 1
    indentation = 0
    for (position = 1; position <= import_count; position++) {
        if (chance(30)) {
            put("import")
            put_path(imports[position])
            line_end[token_count] = "required"
        }
    }
    line_start = token_count + 1
    count = 15 + random(11)
    for (position = 1; position <= count; position++) {
        put_declaration()
        finish_line()
        line_end[token_count] = "required"
    }
}
