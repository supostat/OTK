function put_match(depth,    count, position) {
    put("match")
    if (chance(20)) {
        put("move")
    }
    put_operation(depth - 1, LOOSEST_LEVEL, 1)
    count = random(5)
    if (count == 0) {
        put_empty_body()
        return
    }
    open_lines()
    for (position = 1; position <= count; position++) {
        put_pattern()
        while (chance(20)) {
            put("|")
            put_pattern()
        }
        put("=>")
        if (chance(35)) {
            put_block(depth - 1)
        } else {
            put_expression(depth - 1)
        }
        end_item_line(position == count)
    }
    close_lines()
}

function put_pattern(    form) {
    form = random(100)
    if (form < 15) {
        put("_")
    } else if (form < 25) {
        put(pick(integers, integer_count))
    } else if (form < 35) {
        put_prefix("-")
        put(pick(integers, integer_count))
    } else if (form < 42) {
        put(pick(booleans, boolean_count))
    } else if (form < 50) {
        put(pick(bytes, byte_count))
    } else if (form < 60) {
        put(pick(plain_texts, plain_text_count))
    } else if (form < 70) {
        put("None")
    } else if (form < 85) {
        put(pick_word("Some Ok Err"))
        put_bindings()
    } else {
        put_path(pick_word("Shape.Dot Token.Name ast.Node.Leaf"))
        if (chance(70)) {
            put_bindings()
        }
    }
}

function put_bindings(    count, position) {
    put_joint("(")
    count = 1 + random(3)
    for (position = 1; position <= count; position++) {
        put_name_or_discard()
        if (chance(25)) {
            put_declared_type()
        }
        end_item(position == count)
    }
    put_attached(")")
}
