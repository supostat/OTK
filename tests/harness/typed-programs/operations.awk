function operation_forms(type) {
    if (is_in_constant) {
        return is_generic(type, "Vec") ? " list list" : ""
    }
    if (type == "i64") {
        return " length length" (is_in_condition ? "" : " widened wrapping" (refinement_of(type) == "" ? "" : " raw"))
    }
    if (type == "bool") {
        return " question question"
    }
    if (is_in_condition) {
        return ""
    }
    if (is_integer(type)) {
        return " wrapping" (type == "u8" ? " byte byte narrowed" : type == "u64" ? " widened hashed" : " narrowed")
    }
    if (type == "Str") {
        return " interpolation interpolation slice trim blank"
    }
    if (type == "Vec<Str>") {
        return " parts parts"
    }
    if (is_generic(type, "Id")) {
        return mutable_places_of("Pool<" element_of(type) ">") == "" ? "" : " added added"
    }
    if (form_of[type] == "refinement") {
        return " checked"
    }
    return is_generic(type, "Option") && searches_for(type) != "" ? " found found" : ""
}

function refinement_of(type,    position) {
    for (position = 1; position <= declared_count; position++) {
        if (form_of[declared[position]] == "refinement" && base[declared[position]] == type) {
            return declared[position]
        }
    }
    return ""
}

function put_operation(form, type, depth) {
    if (form == "length") {
        put_value(receiver_type("length"), depth, 0, 0, POSTFIX_LEVEL)
        put_method("len", "", 0)
    } else if (form == "widened") {
        put_value(pick_word("i64 u8 u32 u64"), depth, 0, 0, POSTFIX_LEVEL)
        put_method("to_" type, "", 0)
    } else if (form == "raw") {
        put_value(refinement_of(type), depth, 0, 0, POSTFIX_LEVEL)
        put_method("raw", "", 0)
    } else if (form == "wrapping") {
        put_value(type, depth, 0, 0, POSTFIX_LEVEL)
        put_method(pick_word("wrapping_add wrapping_sub wrapping_mul"), type, depth)
    } else if (form == "byte") {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        put_index("Str", depth)
    } else if (form == "narrowed") {
        put_narrowed(type, depth)
        put(".unwrap()")
    } else if (form == "hashed") {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        put_method("hash", "", 0)
    } else if (form == "question") {
        put_question(receiver_type("question"), depth)
    } else if (form == "interpolation") {
        put_interpolation()
    } else if (form == "slice") {
        put_slice(depth)
    } else if (form == "trim") {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        put_method("trim", "", 0)
    } else if (form == "blank") {
        put("Str.new()")
    } else if (form == "parts") {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        if (chance(50)) {
            put_method("split", "Str", depth)
        } else {
            put_method("lines", "", 0)
        }
    } else if (form == "checked") {
        put(type)
        put_method("check", base[type], depth)
        put(".unwrap()")
    } else if (form == "added") {
        put_changed_place(pick_word(mutable_places_of("Pool<" element_of(type) ">")), "add", element_of(type), depth)
    } else {
        put_search(pick_word(searches_for(type)), element_of(type), depth)
    }
}

function receiver_type(operation,    tries, type) {
    for (tries = 0; tries < 5 && place_count > 0; tries++) {
        type = place_type[1 + random(place_count)]
        if (type == "Str" || is_generic(type, "Vec") || is_generic(type, "Map")) {
            return type
        }
        if (operation == "length" ? is_generic(type, "Pool") : is_generic(type, "Option") || is_outcome(type)) {
            return type
        }
    }
    return "Str"
}

function put_method(name, argument_type, depth,    outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    put("." name)
    offer_change("E0208 method", piece_count, piece_count, ".unknown_method")
    put("(")
    if (argument_type != "") {
        put("")
        offer_change("E0705 label of a built-in method", piece_count, piece_count, "value: ")
        put_expected("argument of a built-in method", argument_type, depth, 0, 0)
    }
    put(")")
    offer_change("E0216 built-in method", piece_count, piece_count, argument_type == "" ? "1)" : ", 1)")
    offer_change("E0404 built-in method", piece_count, piece_count, ")?")
    is_in_head = outer_is_in_head
}

function put_changed_place(place, name, argument_type, depth,    local) {
    local = place_local[place]
    put_place(place)
    local_is_excluded[local]++
    put_method_with_moved_argument(name, argument_type, depth)
    local_is_excluded[local]--
}

function put_method_with_moved_argument(name, argument_type, depth,    outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    put("." name)
    offer_change("E0208 method", piece_count, piece_count, ".unknown_method")
    put("(")
    put_moved_argument(argument_type, depth)
    put(")")
    is_in_head = outer_is_in_head
}

function put_moved_argument(type, depth,    local) {
    local = movable_local(type)
    if (local > 0 && chance(60)) {
        put("move ")
        put_moved_local(local)
    } else {
        put_expected("moved argument", type, depth, 1, 0)
    }
}

function put_narrowed(type, depth,    outer_is_in_head) {
    outer_is_in_head = is_in_head
    is_in_head = 0
    put(type ".from(")
    put_value(pick_word("i64 i64 u8 u32 u64"), depth, 0, 0, 0)
    put(")")
    offer_change("E0216 conversion", piece_count, piece_count, ", 1)")
    is_in_head = outer_is_in_head
}

function put_question(type, depth) {
    if (is_outcome(type)) {
        put_place(pick_word(places_of(type, 0)))
        put_method(pick_word("is_ok is_err"), "", 0)
        return
    }
    put_value(type, depth, 0, 0, POSTFIX_LEVEL)
    if (type == "Str") {
        put_method(pick_word("starts_with ends_with"), "Str", depth)
    } else if (is_generic(type, "Vec")) {
        put_method("is_empty", "", 0)
    } else if (is_generic(type, "Map")) {
        put_method("has", key_of(type), depth)
    } else {
        put_method(pick_word("is_some is_none"), "", 0)
    }
}

function put_interpolation(    places, count, text, place) {
    places = printable_places()
    text = "\"a "
    for (count = random(3); count > 0 && places != ""; count--) {
        place = pick_word(places)
        use_local(place_local[place])
        text = text "${" place_text[place] "}, "
    }
    put(text "b\"")
    offer_change("E0205 name in a string", piece_count, piece_count, "\"a ${unknown_name}\"")
    place = pick_unprintable_place()
    if (place > 0) {
        offer_change("E0213 value in a string", piece_count, piece_count, "\"${" place_text[place] "}\"")
    }
}

function pick_unprintable_place(    tries, place) {
    for (tries = 0; tries < 5 && place_count > 0; tries++) {
        place = 1 + random(place_count)
        if (is_name_with_fields(place) && !is_printable(place_type[place]) && has_settled_name(place_local[place])) {
            return place
        }
    }
    return 0
}

function put_slice(depth,    outer_is_in_head) {
    put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
    outer_is_in_head = is_in_head
    is_in_head = 0
    put(".slice(")
    put_expected("argument of a built-in method", "i64", depth, 0, 0)
    put(", ")
    put_expected("argument of a built-in method", "i64", depth, 0, 0)
    put(")")
    is_in_head = outer_is_in_head
}

function searches_for(type,    element, searches) {
    element = element_of(type)
    searches = ""
    if (element == "i64") {
        searches = " find parse_i64"
    } else if (element == "u32") {
        searches = " parse_u32 from"
    } else if (element == "u8") {
        searches = " from"
    } else if (element == "Str") {
        searches = " from_bytes"
    } else if (form_of[element] == "refinement") {
        searches = " check"
    }
    if (mutable_places_of("Vec<" element ">") != "") {
        searches = searches " pop pop"
    }
    if (is_copyable(element) && maps_with(element) != "") {
        searches = searches " get get"
    }
    return searches
}

function maps_with(element,    places, place) {
    places = ""
    for (place = 1; place <= place_count; place++) {
        if (is_generic(place_type[place], "Map") && element_of(place_type[place]) == element) {
            places = places " " place
        }
    }
    return places
}

function put_search(search, element, depth,    place, key) {
    if (search == "find") {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        put_method("find", "Str", depth)
    } else if (search ~ /^parse_/) {
        put_value("Str", depth, 0, 0, POSTFIX_LEVEL)
        put_method(search, "", 0)
    } else if (search == "from") {
        put_narrowed(element, depth)
    } else if (search == "from_bytes") {
        put("Str")
        put_method_with_moved_argument("from_bytes", "Vec<u8>", depth)
    } else if (search == "check") {
        put(element)
        put_method("check", base[element], depth)
    } else if (search == "pop") {
        put_place(pick_word(mutable_places_of("Vec<" element ">")))
        put_method("pop", "", 0)
    } else {
        place = pick_word(maps_with(element))
        key = key_of(place_type[place])
        put_place(place)
        put_method("get", key, depth)
    }
}
