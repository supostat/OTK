function put_expression(depth,    form) {
    form = random(100)
    if (form < 5) {
        put("try")
        put_call(depth)
    } else if (form < 9) {
        put("return")
        if (chance(60)) {
            put_operation(depth - 1, LOOSEST_LEVEL, 0)
        }
    } else if (form < 12) {
        put("fail")
        put_operation(depth - 1, LOOSEST_LEVEL, 0)
    } else if (form < 13) {
        put("break")
    } else if (form < 14) {
        put("continue")
    } else {
        put_operation(depth, LOOSEST_LEVEL, 0)
    }
}

function put_operation(depth, level, is_condition,    operator) {
    if (level > TIGHTEST_LEVEL) {
        put_unary(depth, is_condition)
    } else if (depth <= 0 || chance(85)) {
        put_operation(depth, level + 1, is_condition)
    } else {
        operator = pick_word(operators[level])
        put_operation(depth - 1, level == COMPARISON_LEVEL ? level + 1 : level, is_condition)
        put(operator)
        put_operation(depth - 1, level + 1, is_condition)
    }
}

function put_unary(depth, is_condition) {
    if (chance(8)) {
        if (chance(50)) {
            put_prefix("-")
        } else {
            put_prefix("!")
        }
        put_unary(depth, is_condition)
    } else {
        put_postfix(depth, is_condition)
    }
}

function put_postfix(depth, is_condition) {
    put_primary(depth, is_condition)
    if (depth > 0) {
        while (chance(35)) {
            put_link(depth)
        }
    }
}

function put_link(depth,    form) {
    form = random(100)
    if (form < 35) {
        put_joint(".")
        put_name()
    } else if (form < 65) {
        put_joint(".")
        put_name()
        put_arguments(depth)
    } else if (form < 80) {
        put_index(depth)
    } else if (form < 85) {
        put_arguments(depth)
    } else {
        put_attached("?")
    }
}

function put_primary(depth, is_condition,    form) {
    form = depth > 0 ? random(100) : random(44)
    if (form < 22) {
        put_name()
    } else if (form < 36) {
        put_literal()
    } else if (form < 39) {
        put(pick(constants, constant_count))
    } else if (form < 42) {
        put("self")
    } else if (form < 44) {
        put_member_of_type()
    } else if (form < 56) {
        put_call(depth)
    } else if (form < 63) {
        put_vector(depth)
    } else if (form < 69) {
        put_parenthesized(depth)
    } else if (form < 71) {
        put_generic_type(1)
    } else if (form < 74) {
        put_new_collection()
    } else if (form < 77) {
        put_jump(depth, is_condition)
    } else if (form < 90) {
        put_conditional(depth, 1)
    } else if (form < 94) {
        put_match(depth)
    } else if (is_condition) {
        put_name()
    } else {
        put_struct_literal(depth)
    }
}

function put_member_of_type() {
    if (chance(30)) {
        put(pick(primitives, primitive_count))
        put_joint(".")
        put_name()
    } else {
        put(pick(types, type_count))
        put_joint(".")
        put(pick(types, type_count))
    }
}

function put_jump(depth, is_condition) {
    if (chance(50)) {
        put(pick(loop_jumps, loop_jump_count))
    } else {
        put(pick(function_jumps, function_jump_count))
        put_unary(depth - 1, is_condition)
    }
}

function put_call(depth) {
    if (chance(20)) {
        put_member_of_type()
    } else {
        put_name()
    }
    put_arguments(depth)
}

function put_arguments(depth,    count, position) {
    put_joint("(")
    count = random(4)
    for (position = 1; position <= count; position++) {
        if (chance(30)) {
            put_name()
            put_attached(":")
        }
        put_passing_mode(20)
        put_expression(depth - 1)
        end_item(position == count)
    }
    put_attached(")")
}

function put_index(depth) {
    put_joint("[")
    put_expression(depth - 1)
    put_attached("]")
}

function put_vector(depth,    count, position) {
    put_prefix("[")
    count = random(4)
    for (position = 1; position <= count; position++) {
        put_expression(depth - 1)
        end_item(position == count)
    }
    put_attached("]")
}

function put_parenthesized(depth) {
    put_prefix("(")
    put_expression(depth - 1)
    put_attached(")")
}

function put_new_collection() {
    put_generic_type(1)
    put_joint(".")
    put("new")
    put_joint("(")
    put_attached(")")
}

function put_struct_literal(depth,    count, position) {
    put(pick(types, type_count))
    count = random(4)
    if (count == 0) {
        put_empty_body()
        return
    }
    put("{")
    for (position = 1; position <= count; position++) {
        put_name()
        put_attached(":")
        put_expression(depth - 1)
        end_item(position == count)
    }
    put("}")
}

function put_conditional(depth, is_value) {
    if (is_value && chance(60)) {
        depth = 1
    }
    put("if")
    put_operation(depth - 1, LOOSEST_LEVEL, 1)
    put_branch(depth - 1, is_value)
    while (chance(20)) {
        put("else")
        put("if")
        put_operation(depth - 1, LOOSEST_LEVEL, 1)
        put_branch(depth - 1, is_value)
    }
    if (is_value || chance(50)) {
        put("else")
        put_branch(depth - 1, is_value)
    }
}

function put_branch(depth, is_value) {
    if (is_value && chance(85)) {
        put("{")
        put_expression(depth)
        line_end[token_count] = "allowed"
        put("}")
    } else {
        put_block(depth)
    }
}
