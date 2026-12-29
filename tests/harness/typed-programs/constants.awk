function declare_constants(    position) {
    constant_count = 2 + random(3)
    for (position = 1; position <= constant_count; position++) {
        constant_name[position] = take_name(constant_words, "module")
        constant_type[position] = pick_constant_type()
    }
}

function pick_constant_type(    type) {
    type = pick_type(0)
    if (form_of[type] == "struct" || form_of[type] == "enum") {
        type = "i64"
    }
    return chance(15) ? "Vec<" type ">" : type
}

function put_constants(    position) {
    is_in_constant = 1
    for (visible_constant_count = 0; visible_constant_count < constant_count; visible_constant_count = position) {
        position = visible_constant_count + 1
        start_line()
        put(chance(50) ? "pub " : "")
        put("const " constant_name[position] ": ")
        put_type(constant_type[position])
        put(" = ")
        put_constant_value(constant_type[position])
        offer_copied_line("E0204 constant")
        put_empty_line()
    }
    is_in_constant = 0
}

function put_constant_value(type,    first) {
    first = piece_count + 1
    put_expected("constant", type, 1, 0, 0)
    if (type == "i64") {
        offer_change("E0222 constant", first, piece_count, "\"text\".len()")
    } else if (type == "Str") {
        offer_change("E0222 constant", first, piece_count, "Str.new()")
    } else if (is_generic(type, "Vec")) {
        offer_change("E0222 constant", first, piece_count, type ".new()")
    }
}
