function operator_forms(type) {
    if (is_in_constant) {
        return type == "i64" || type == "f64" ? " by_arithmetic" : type == "bool" ? " by_order by_equality" : ""
    }
    if (type == "i64" || type == "f64") {
        return " by_arithmetic by_arithmetic by_arithmetic by_minus"
    }
    if (is_number(type)) {
        return " by_arithmetic by_arithmetic"
    }
    return type == "bool" ? " by_order by_order by_equality by_equality by_logic by_not" : ""
}

function put_operator(form, type, depth, is_known, level) {
    if (form == "by_arithmetic") {
        put_arithmetic(type, depth, is_known, level)
    } else if (form == "by_order") {
        put_binary(operand_type("order"), pick_word("< <= > >="), COMPARISON_LEVEL, depth, 0, level)
    } else if (form == "by_equality") {
        put_binary(operand_type("equality"), pick_word("== !="), COMPARISON_LEVEL, depth, 0, level)
    } else if (form == "by_logic") {
        if (chance(50)) {
            put_binary("bool", "&&", AND_LEVEL, depth, 1, level)
        } else {
            put_binary("bool", "||", OR_LEVEL, depth, 1, level)
        }
    } else {
        put_prefix(form == "by_not" ? "!" : "-", type, depth, is_known, level)
    }
}

function operand_type(operation,    tries, type) {
    for (tries = 0; tries < 5 && place_count > 0; tries++) {
        type = place_type[1 + random(place_count)]
        if (is_in_constant && type != "f64" && type != "Str" && type != "bool") {
            continue
        }
        if (operation == "order" ? is_ordered(type) : is_comparable(type)) {
            return type
        }
    }
    return "i64"
}

function put_arithmetic(type, depth, is_known, level,    operator) {
    operator = is_in_constant ? "+" : pick_word(type == "f64" ? "+ - * /" : "+ - * / %")
    put_binary(type, operator, operator ~ /^[+-]$/ ? SUM_LEVEL : PRODUCT_LEVEL, depth, is_known, level)
}

function put_binary(type, operator, operator_level, depth, is_known, level,    outer_is_in_head, left_level, is_anchored) {
    outer_is_in_head = is_in_head
    if (operator_level < level) {
        put("(")
        is_in_head = 0
    }
    left_level = operator_level == COMPARISON_LEVEL ? SUM_LEVEL : operator_level
    if (operator == "/" || operator == "%") {
        put_value(type, depth, 0, 0, left_level)
        put(" " operator " ")
        put_divisor(type)
    } else if (is_number(type) && chance(25)) {
        put_literal(type, left_level)
        put(" " operator " ")
        if (is_known && chance(30)) {
            put_literal(type, operator_level + 1)
        } else {
            put_value(type, depth, 0, 0, operator_level + 1)
        }
    } else {
        is_anchored = put_anchor(type, depth, 0, left_level)
        put(" " operator " ")
        if (operator_level == COMPARISON_LEVEL && !is_ordered(type)) {
            offer_change("E0213 comparison", piece_count, piece_count, " < ")
        }
        put_beside("operand", type, depth, 0, operator_level + 1, is_anchored)
    }
    if (operator_level < level) {
        put(")")
    }
    is_in_head = outer_is_in_head
}

function put_divisor(type) {
    put(type == "f64" ? pick_word("2.0 0.5") : pick_word("2 3 7"))
    offer_change("E0209 divisor", piece_count, piece_count, pick_word("true \"text\""))
}

function put_prefix(operator, type, depth, is_known, level,    needs_parentheses, outer_is_in_head) {
    outer_is_in_head = is_in_head
    needs_parentheses = PREFIX_LEVEL < level
    if (needs_parentheses) {
        put("(")
        is_in_head = 0
    }
    put(operator)
    if (operator == "!") {
        offer_change("E0213 prefix", piece_count, piece_count, "-")
    } else {
        offer_change("E0209 prefix", piece_count, piece_count, "!")
    }
    put_value(type, depth, 0, is_known, POSTFIX_LEVEL)
    if (needs_parentheses) {
        put(")")
    }
    is_in_head = outer_is_in_head
}
