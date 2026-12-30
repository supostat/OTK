function put_specification(    key_count, requires_count, ensures_count, is_long) {
    gather_places()
    requires_count = printable_places() != "" && chance(25) ? 1 + random(2) : 0
    ensures_count = has_checkable_result() && chance(25)
    key_count = (current_needs != "") + (current_errors != "") + (requires_count > 0) + ensures_count
    if (key_count == 0) {
        return
    }
    is_long = key_count > 1
    start_line()
    put("@spec(")
    line_of_block[current_function] = line_count
    opening_of_block[current_function] = piece_count
    block_is_long[current_function] = is_long
    lone_key_is_long[current_function] = !is_long && requires_count > 1
    nesting += is_long
    if (current_needs != "") {
        put_set("needs", current_needs, is_long)
    }
    if (current_errors != "") {
        put_set("fails", current_errors, is_long)
    }
    if (requires_count > 0) {
        put_requirements(requires_count, is_long)
    }
    if (ensures_count > 0) {
        put_promise(is_long)
    }
    nesting -= is_long
    if (is_long) {
        start_line()
    }
    put(")")
    closing_of_block[current_function] = piece_count
}

function start_key(name, is_long) {
    if (is_long) {
        start_line()
    }
    put(name ": {")
}

function end_key(is_long) {
    put(is_long ? "}," : "}")
}

function put_set(key, names, is_long,    count, position, words) {
    start_key(key, is_long)
    line_of_set[current_function, key] = line_count
    count = split(names, words, " ")
    for (position = 1; position <= count; position++) {
        put(position == 1 ? " " : ", ")
        if (key == "needs") {
            put(words[position])
        } else {
            put_type_name(words[position])
            mention_error(words[position])
        }
        piece_of_name[current_function, key, position] = piece_count
    }
    put(" ")
    end_key(is_long)
}

function put_requirements(count, is_long,    position) {
    is_in_condition = 1
    start_key("requires", is_long)
    if (count == 1) {
        put(" ")
        put_condition()
        put(" ")
    } else {
        nesting++
        for (position = 1; position <= count; position++) {
            start_line()
            put_condition()
            put(",")
        }
        nesting--
        start_line()
    }
    end_key(is_long)
    is_in_condition = 0
}

function put_condition(    place, type) {
    gather_places()
    place = pick_word(printable_places())
    type = place_type[place]
    put_place(place)
    put(" " pick_comparison(type) " ")
    put_expected("operand of a condition", type, 1, 0, SUM_LEVEL)
    offer_effect_in_a_condition("E0304 requires")
}

function pick_comparison(type) {
    return pick_word(is_ordered(type) ? "== != < >" : "== !=")
}

function has_checkable_result() {
    return is_printable(current_result) || is_generic(current_result, "Vec") || is_generic(current_result, "Option")
}

function put_promise(is_long) {
    is_in_condition = 1
    start_key("ensures", is_long)
    put(" result")
    if (is_generic(current_result, "Vec")) {
        put(".len() >= ")
        put_expected("operand of a condition", "i64", 1, 0, SUM_LEVEL)
    } else if (is_generic(current_result, "Option")) {
        put(pick_word(".is_some() .is_none()") " == ")
        put_expected("operand of a condition", "bool", 1, 0, SUM_LEVEL)
    } else {
        put(" " pick_comparison(current_result) " ")
        put_value_on_entry()
    }
    offer_effect_in_a_condition("E0304 ensures")
    put(" ")
    end_key(is_long)
    is_in_condition = 0
}

function put_value_on_entry(    places) {
    gather_places()
    places = places_of(current_result, 0)
    if (places != "" && is_copyable(current_result) && chance(60)) {
        put("old(")
        put_place(pick_word(places))
        put(")")
    } else {
        put_expected("operand of a condition", current_result, 1, 0, SUM_LEVEL)
    }
}
