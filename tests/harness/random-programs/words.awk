function prepare_words() {
    name_count = split("a b x count total index source_text first_value left right node path old result needs spec", names, " ")
    type_count = split("Token Shape ParseError T Io", types, " ")
    primitive_count = split("i64 u8 u32 u64 f64 bool Str", primitives, " ")
    generic_count = split("Vec Map Pool Option Id", generics, " ")
    constant_count = split("LIMIT MAX_DEPTH X1", constants, " ")
    import_count = split("ast lexer lexer.TokenKind parse.tree.Node std.fs std.fs.FsError std.io", imports, " ")
    effect_count = split("env fs io proc rand time", effects, " ")
    error_count = split("FsError IoError ParseError", errors, " ")
    passing_mode_count = split("mut move", passing_modes, " ")
    loop_jump_count = split("break continue", loop_jumps, " ")
    function_jump_count = split("return fail", function_jumps, " ")
    stretch = "_with_a_long_name_that_fills_the_line_up_to_one_hundred_columns"
}

function prepare_literals() {
    integer_count = split("0 1 42 0x2A 1234567", integers, " ")
    float_count = split("3.14 0.5 100.0", floats, " ")
    boolean_count = split("true false", booleans, " ")
    bytes[++byte_count] = "'a'"
    bytes[++byte_count] = "' '"
    bytes[++byte_count] = "'/'"
    bytes[++byte_count] = "'\"'"
    bytes[++byte_count] = "'\\''"
    bytes[++byte_count] = "'\\\\'"
    bytes[++byte_count] = "'\\n'"
    plain_texts[++plain_text_count] = "\"\""
    plain_texts[++plain_text_count] = "\"text\""
    plain_texts[++plain_text_count] = "\"it's // no comment\""
    plain_texts[++plain_text_count] = "\"/// no documentation\""
    plain_texts[++plain_text_count] = "\"\\\"quoted\\\" \\$5\\n\""
    plain_texts[++plain_text_count] = "\"\\\\\""
    interpolated_texts[++interpolated_text_count] = "\"${total}\""
    interpolated_texts[++interpolated_text_count] = "\"a  ${user.name} // and ${b}\""
    documentation_lines[++documentation_line_count] = "/// A line of documentation."
    documentation_lines[++documentation_line_count] = "///"
    documentation_lines[++documentation_line_count] = "///without a blank"
    documentation_lines[++documentation_line_count] = "///  blanks around it's \"text\"  "
}

function prepare_operators(    count, position, words) {
    LOOSEST_LEVEL = 1
    COMPARISON_LEVEL = 3
    TIGHTEST_LEVEL = 5
    operators[1] = "||"
    operators[2] = "&&"
    operators[3] = "== != < <= > >="
    operators[4] = "+ -"
    operators[5] = "* / %"
    count = split("|| && == != < <= > >= + - * / % .. , = => -> : . | {", words, " ")
    for (position = 1; position <= count; position++) {
        cannot_end_statement[words[position]] = 1
    }
}

function put_name(    word) {
    word = pick(names, name_count)
    if (chance(25)) {
        word = word "_"
        word = word pick(names, name_count)
    }
    put(word)
    is_stretchable[token_count] = 1
}

function put_name_or_discard() {
    if (chance(15)) {
        put("_")
    } else {
        put_name()
    }
}

function put_path(path,    position, segment_count, segments) {
    segment_count = split(path, segments, ".")
    put(segments[1])
    for (position = 2; position <= segment_count; position++) {
        put_joint(".")
        put(segments[position])
    }
}

function put_literal(    form) {
    form = random(100)
    if (form < 30) {
        put(pick(integers, integer_count))
    } else if (form < 40) {
        put(pick(floats, float_count))
    } else if (form < 50) {
        put(pick(booleans, boolean_count))
    } else if (form < 65) {
        put(pick(bytes, byte_count))
    } else if (form < 80) {
        put(pick(plain_texts, plain_text_count))
    } else if (form < 95) {
        put(pick(interpolated_texts, interpolated_text_count))
    } else {
        put("\"жук\"")
        columns[token_count] = 5
    }
}
