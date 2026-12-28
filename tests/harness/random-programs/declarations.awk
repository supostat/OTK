function put_declaration(    form) {
    put_documentation(30)
    form = random(20)
    if (form < 2) {
        put_constant()
    } else if (form < 5) {
        put_structure()
    } else if (form < 8) {
        put_enumeration()
    } else if (form < 10) {
        put_refinement()
    } else if (form < 17) {
        put_function()
    } else {
        put_test()
    }
}

function put_documentation(percent) {
    while (chance(percent)) {
        put(pick(documentation_lines, documentation_line_count))
        line_end[token_count] = "required"
        line_start = token_count + 1
    }
}

function put_visibility() {
    if (chance(40)) {
        put("pub")
    }
}

function put_constant() {
    put_visibility()
    put("const")
    put(pick(constants, constant_count))
    put_declared_type()
    put("=")
    put_operation(3, LOOSEST_LEVEL, 0)
}

function put_structure(    count, position) {
    put_visibility()
    put("struct")
    put(pick(types, type_count))
    count = random(5)
    if (count == 0) {
        put_empty_body()
        return
    }
    open_lines()
    for (position = 1; position <= count; position++) {
        put_documentation(20)
        put_name()
        put_declared_type()
        end_item_line(position == count)
    }
    close_lines()
}

function put_enumeration(    count, position) {
    put_visibility()
    put("enum")
    put(pick(types, type_count))
    count = random(5)
    if (count == 0) {
        put_empty_body()
        return
    }
    open_lines()
    for (position = 1; position <= count; position++) {
        put_documentation(20)
        put(pick(types, type_count))
        if (chance(50)) {
            put_payload_types()
        }
        end_item_line(position == count)
    }
    close_lines()
}

function put_payload_types(    count, position) {
    put_joint("(")
    count = 1 + random(3)
    for (position = 1; position <= count; position++) {
        put_type(2)
        end_item(position == count)
    }
    put_attached(")")
}

function put_refinement() {
    put_visibility()
    put("type")
    put(pick(types, type_count))
    put("=")
    put_type(1)
    put("where")
    put_operation(3, LOOSEST_LEVEL, 0)
}

function put_function() {
    put_specification()
    put_visibility()
    put("fn")
    put_name()
    put_parameters()
    if (chance(60)) {
        put("->")
        put_type(2)
    }
    put_block(3)
}

function put_parameters(    count, position) {
    put_joint("(")
    count = random(5)
    for (position = 1; position <= count; position++) {
        put_passing_mode(30)
        if (position == 1 && chance(25)) {
            put("self")
        } else {
            put_name_or_discard()
        }
        put_declared_type()
        end_item(position == count)
    }
    put_attached(")")
}

function put_test() {
    put_specification()
    put("test")
    put(pick(plain_texts, plain_text_count))
    put_block(3)
}

function put_passing_mode(percent) {
    if (chance(percent)) {
        put(pick(passing_modes, passing_mode_count))
    }
}

function put_declared_type() {
    put_attached(":")
    put_type(2)
}

function put_type(depth,    form) {
    form = random(10)
    if (form < 3 && depth > 0) {
        put_generic_type(depth)
    } else if (form < 5) {
        put_path("fs.FsError")
    } else if (form < 8) {
        put(pick(primitives, primitive_count))
    } else {
        put(pick(types, type_count))
    }
}

function put_generic_type(depth,    count, position) {
    put(pick(generics, generic_count))
    put_joint("<")
    count = 1 + random(2)
    for (position = 1; position <= count; position++) {
        put_type(depth - 1)
        end_item(position == count)
    }
    put_attached(">")
    hides_line_end[token_count] = 0
}
