function put_expected(kind, type, depth, is_owned, level,    first, wrong) {
    gather_places()
    wrong = wrong_value(type)
    first = piece_count + 1
    put_value(type, depth, is_owned, 1, level)
    offer_change("E0209 " kind, first, piece_count, wrong)
}

function put_beside(kind, type, depth, is_owned, level, is_anchored) {
    if (is_anchored) {
        put_expected(kind, type, depth, is_owned, level)
    } else {
        put_value(type, depth, is_owned, 1, level)
    }
}

function put_anchor(type, depth, is_owned, level,    first, text) {
    first = piece_count + 1
    put_value(type, depth, is_owned, 0, level)
    text = text_of_pieces(first, piece_count)
    gsub(/Some/, "", text)
    return text ~ /[G-Zg-wyz_"'.]/
}

function wrong_value(type,    wrong) {
    wrong = chance(50) && !is_in_constant ? place_of_another_type(type) : ""
    if (wrong != "") {
        return wrong
    }
    if (base_of(type) == "Str") {
        return pick_word("1 true 'a' [\"text\"]")
    }
    if (type == "bool") {
        return pick_word("1 \"text\" [true]")
    }
    if (is_integer(base_of(type))) {
        return pick_word("true \"text\" 1.5 [1]")
    }
    return pick_word("true \"text\" 1")
}

function put_value(type, depth, is_owned, is_known, level,    forms) {
    gather_places()
    forms = simplest_forms(type, is_known)
    if (places_of(type, is_owned) != "") {
        forms = forms " place place place place"
    }
    if (depth > 0) {
        forms = forms operator_forms(type) operation_forms(type)
        if (!is_in_constant && !is_in_condition) {
            forms = forms composed_forms(type, is_owned)
        }
    }
    put_form(pick_word(forms), type, depth - 1, is_owned, is_known, level)
}

function simplest_forms(type, is_known) {
    if (is_generic(type, "Id")) {
        return ""
    }
    if (is_generic(type, "Vec")) {
        return is_known ? " empty" : " new"
    }
    if (is_generic(type, "Option")) {
        return is_known ? " none" : can_be_inferred(element_of(type)) ? " some" : ""
    }
    if (is_generic(type, "Map") || is_generic(type, "Pool")) {
        return " new"
    }
    if (form_of[type] == "struct" || form_of[type] == "enum") {
        return " " form_of[type]
    }
    if (is_known || type == "i64" || type == "f64" || type == "bool" || type == "Str") {
        return " literal literal"
    }
    if (form_of[type] == "refinement") {
        return " checked"
    }
    return type == "u64" ? " hashed" : " narrowed"
}

function can_be_inferred(type) {
    if (is_generic(type, "Id")) {
        return places_of(type, 0) != ""
    }
    return !is_generic(type, "Option") || places_of(type, 1) != "" || can_be_inferred(element_of(type))
}

function composed_forms(type, is_owned,    forms) {
    forms = chance(40) && can_be_inferred(type) ? " unwrapped" : ""
    if (containers_of(type, is_owned) != "") {
        forms = forms " element element element"
    }
    if (outcomes_of(type) != "") {
        forms = forms " unwrapped_outcome unwrapped_outcome"
    }
    if (callable_functions(type) != "") {
        forms = forms " call call call"
    }
    if (is_generic(type, "Vec")) {
        forms = forms " new" (can_be_inferred(element_of(type)) ? " list list list" : "")
    }
    if (is_generic(type, "Option") && can_be_inferred(element_of(type))) {
        forms = forms " some some"
    }
    if (has_memory_import && !is_generic(type, "Id") && mutable_places_of(type) != "") {
        forms = forms " replaced"
    }
    return forms
}

function put_form(form, type, depth, is_owned, is_known, level) {
    if (form == "literal") {
        put_literal(type, level)
    } else if (form == "place") {
        put_place(pick_word(places_of(type, is_owned)))
        offer_mark_of_a_place()
        put_copy(type, is_owned)
    } else if (form == "element") {
        put_element(pick_word(containers_of(type, is_owned)), depth)
        put_copy(type, is_owned)
    } else if (form == "empty") {
        put("[]")
    } else if (form == "new") {
        put_type(type)
        put(".new()")
    } else if (form == "list") {
        put_list(type, depth, is_known)
    } else if (form == "none") {
        put("None")
    } else if (form == "some") {
        put_some(type, depth, is_known)
    } else if (form == "struct") {
        put_structure(type, depth)
    } else if (form == "enum") {
        put_variant(type, depth)
    } else if (form == "unwrapped") {
        put_value("Option<" type ">", depth, !is_copyable(type), 0, POSTFIX_LEVEL)
        put(".unwrap()")
    } else if (form == "unwrapped_outcome") {
        put_place(pick_word(outcomes_of(type)))
        put_method("unwrap", "", 0)
    } else if (form == "call") {
        put_call(pick_word(callable_functions(type)), depth, 0)
    } else if (form == "replaced") {
        put_replacement(type, depth)
    } else if (form ~ /^by_/) {
        put_operator(form, type, depth, is_known, level)
    } else {
        put_operation(form, type, depth)
    }
}

function put_copy(type, is_owned) {
    if (is_owned && !is_copyable(type)) {
        put(".clone()")
        offer_change("E0208 method", piece_count, piece_count, ".unknown_method()")
        offer_change("E0216 method", piece_count, piece_count, ".clone(1)")
    }
}

function offer_mark_of_a_place() {
    if (!is_in_constant) {
        put("")
        offer_change("E0405 place", piece_count, piece_count, "?")
    }
}

function put_literal(type, level,    first) {
    first = piece_count + 1
    put(literal_of(type, level))
    type = base_of(type)
    if (type == "u8") {
        offer_change("E0224 literal", first, piece_count, "256")
    } else if (type == "u32") {
        offer_change("E0224 literal", first, piece_count, "4294967296")
    } else if (type == "i64") {
        offer_change("E0224 literal", first, piece_count, "9223372036854775809")
    } else if (type == "u64" && level < POSTFIX_LEVEL) {
        offer_change("E0224 literal", first, piece_count, "-1")
    }
}

function literal_of(type, level) {
    if (form_of[type] == "refinement") {
        return base[type] == "Str" ? "\"text\"" : lowest[type] + random(highest[type] - lowest[type] + 1)
    }
    if (type == "bool") {
        return pick_word("true false")
    }
    if (type == "Str") {
        return pick_word("\"\" \"a\" \"text\" \"\\\"quoted\\\"\" \"\\$5\\n\" \"//\" \"\\\\\"")
    }
    if (type == "f64") {
        return pick_word("0.5 1.0 3.14 100.0")
    }
    if (type == "u8") {
        return pick_word("0 1 7 100 255 0xFF 'a' '\\n' '\\'' '\"'")
    }
    if (type == "u32") {
        return pick_word("0 1 42 4294967295")
    }
    if (type == "u64") {
        return pick_word("0 1 42 18446744073709551615")
    }
    if (is_in_constant) {
        return pick_word("0 1 2 42 -1")
    }
    return pick_word(level < POSTFIX_LEVEL ? "0 1 2 42 0x2A 1234567 -1 -9223372036854775808" : "0 1 2 42 0x2A")
}

function put_element(container, depth,    type) {
    type = place_type[container]
    put_place(container)
    put_index(type, depth)
}

function put_index(type, depth,    outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    put("[")
    if (is_generic(type, "Map")) {
        put_expected("key", key_of(type), depth, 0, 0)
    } else if (is_generic(type, "Pool")) {
        put_expected("identifier", "Id<" element_of(type) ">", 0, 0, 0)
    } else {
        put_expected("index", "i64", depth, 0, 0)
    }
    put("]")
    is_in_head = outer_is_in_head
}

function put_list(type, depth, is_known,    count, position, is_anchored, outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    type = element_of(type)
    count = 1 + random(3)
    put("[")
    for (position = 1; position <= count; position++) {
        if (position > 1) {
            put(", ")
        }
        if (is_known || position > 1) {
            put_beside("element", type, depth, !is_in_constant, 0, is_known || is_anchored)
        } else {
            is_anchored = put_anchor(type, depth, !is_in_constant, 0)
        }
    }
    put("]")
    is_in_head = outer_is_in_head
}

function put_some(type, depth, is_known,    outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    put("Some(")
    if (is_known) {
        put_expected("payload of an option", element_of(type), depth, 1, 0)
    } else {
        put_value(element_of(type), depth, 1, 0, 0)
    }
    put(")")
    is_in_head = outer_is_in_head
}

function put_structure(type, depth,    count, shift, position, field, first, needs_parentheses) {
    needs_parentheses = is_in_head
    is_in_head = 0
    put((needs_parentheses ? "(" : "") type " { ")
    count = field_count[type]
    shift = chance(20) ? random(count) : 0
    for (position = 0; position < count; position++) {
        field = 1 + (position + shift) % count
        first = piece_count + 1
        put(field_name[type, field])
        offer_change("E0208 field of a literal", piece_count, piece_count, "unknown_field")
        put(": ")
        put_expected("field", field_type[type, field], depth, 1, 0)
        offer_change("E0204 field of a literal", piece_count + 1, piece_count + 1, ", " text_of_pieces(first, piece_count))
        put("")
        if (position < count - 1) {
            put(", ")
        }
        if (count == 1 || position < count - 1) {
            offer_change("E0217 field", first, piece_count, "")
        }
    }
    put(needs_parentheses ? " })" : " }")
    is_in_head = needs_parentheses
}

function put_variant(type, depth,    variant, count, position, first, outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    variant = 1 + random(variant_count[type])
    count = payload_count[type, variant]
    put(type)
    mention_error(type)
    offer_change("E0206 type of a variant", piece_count, piece_count, "Unknown")
    put("." variant_name[type, variant])
    offer_change("E0208 variant", piece_count, piece_count, ".UnknownVariant")
    first = piece_count + 1
    for (position = 1; position <= count; position++) {
        put(position == 1 ? "(" : ", ")
        put_expected("payload", payload_type[type, variant, position], depth, 1, 0)
    }
    put(count > 0 ? ")" : "")
    offer_change("E0216 variant", count > 0 ? first : piece_count, piece_count, count > 0 ? "" : "(1)")
    is_in_head = outer_is_in_head
}

function put_replacement(type, depth,    place, local) {
    place = pick_word(mutable_places_of(type))
    local = place_local[place]
    put("mem.replace(mut ")
    put_place(place)
    put(", ")
    local_is_excluded[local]++
    put_expected("argument of the library", type, depth, 1, 0)
    local_is_excluded[local]--
    put(")")
}

function put_initial_value(kind, type, is_known,    form, local) {
    form = random(100)
    local = movable_local(type)
    if (local > 0 && form < 40) {
        put_moved_local(local)
    } else if (form < 55 && nesting < 4) {
        put_match(type, is_known, "value")
    } else if (form < 70) {
        put_choice(type, is_known)
    } else if (is_known) {
        put_expected(kind, type, 2, 1, 0)
    } else {
        put_value(type, 2, 1, 0, 0)
    }
}

function put_choice(type, is_known,    is_anchored) {
    put("if ")
    put_head("condition")
    put(" { ")
    is_anchored = is_known
    if (is_known) {
        put_expected("branch", type, 1, 1, 0)
    } else {
        is_anchored = put_anchor(type, 1, 1, 0)
    }
    if (chance(15)) {
        put(" } else if ")
        put_head("condition")
        put(" { ")
        put_beside("branch", type, 1, 1, 0, is_anchored)
    }
    put(" } else { ")
    put_beside("branch", type, 1, 1, 0, is_anchored)
    put(" }")
}

function put_head(kind) {
    is_in_head = 1
    put_expected(kind, "bool", 2, 0, 0)
    is_in_head = 0
}
