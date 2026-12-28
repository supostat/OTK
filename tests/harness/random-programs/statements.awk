function put_block(depth,    count, position) {
    count = depth > 0 ? random(5) : random(2)
    if (count == 0) {
        put_empty_body()
        return
    }
    open_lines()
    for (position = 1; position <= count; position++) {
        put_statement(depth - 1)
        finish_line()
        line_end[token_count] = (position == count && chance(30)) ? "allowed" : "required"
    }
    close_lines()
}

function put_statement(depth,    form) {
    form = random(100)
    if (form < 25) {
        put_local_variable(depth)
    } else if (form < 35) {
        put_place(depth)
        put("=")
        put_expression(depth)
    } else if (form < 40) {
        put("assert")
        put_operation(depth, LOOSEST_LEVEL, 0)
    } else if (form < 65 || depth <= 0) {
        put_expression(depth)
    } else if (form < 72) {
        put("while")
        put_operation(depth - 1, LOOSEST_LEVEL, 1)
        put_block(depth)
    } else if (form < 80) {
        put_for(depth)
    } else if (form < 92) {
        put_conditional(depth, 0)
    } else {
        put_match(depth)
    }
}

function put_local_variable(depth) {
    if (chance(60)) {
        put("let")
        put_name_or_discard()
    } else {
        put("var")
        put_name()
    }
    if (chance(30)) {
        put_declared_type()
    }
    put("=")
    put_expression(depth)
}

function put_place(depth) {
    if (chance(20)) {
        put("self")
    } else {
        put_name()
    }
    while (chance(40)) {
        if (chance(60)) {
            put_joint(".")
            put_name()
        } else {
            put_index(depth)
        }
    }
}

function put_for(depth) {
    put("for")
    put_name_or_discard()
    put("in")
    put_operation(depth - 1, LOOSEST_LEVEL, 1)
    if (chance(50)) {
        put_joint("..")
        put_operation(depth - 1, LOOSEST_LEVEL, 1)
    }
    put_block(depth)
}
