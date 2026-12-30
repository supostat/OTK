function declare_types(    count, position, form) {
    declared_count = 0
    split("", form_of)
    split("", has_copyable_parts)
    split("", holds_collection)
    count = 3 + random(3)
    for (position = 1; position <= count; position++) {
        form = pick_word("enum struct refinement")
        if (position == 1) {
            form = "enum"
        } else if (position == 2) {
            form = "struct"
        }
        declare_type(take_name(type_words, "module"), form)
    }
}

function declare_type(name, form) {
    form_of[name] = form
    has_copyable_parts[name] = 1
    has_key_parts[name] = 1
    if (form == "enum") {
        declare_variants(name)
    } else if (form == "struct") {
        declare_fields(name)
    } else {
        declare_refinement(name)
    }
    declared[++declared_count] = name
}

function add_part(name, type) {
    if (!is_copyable(type)) {
        has_copyable_parts[name] = 0
    }
    if (!is_key(type)) {
        has_key_parts[name] = 0
    }
    if (holds(type, "Map")) {
        holds_collection[name, "Map"] = 1
    }
    if (holds(type, "Pool")) {
        holds_collection[name, "Pool"] = 1
    }
}

function declare_variants(name,    position, payload) {
    variant_count[name] = 2 + random(3)
    for (position = 1; position <= variant_count[name]; position++) {
        variant_name[name, position] = take_name(variant_words, name)
        if (position > 1 && chance(40)) {
            copy_payload(name, position)
            continue
        }
        payload_count[name, position] = pick_number("0 0 1 1 2")
        for (payload = 1; payload <= payload_count[name, position]; payload++) {
            payload_type[name, position, payload] = pick_type(1)
            add_part(name, payload_type[name, position, payload])
        }
    }
}

function copy_payload(name, position,    payload) {
    payload_count[name, position] = payload_count[name, position - 1]
    for (payload = 1; payload <= payload_count[name, position]; payload++) {
        payload_type[name, position, payload] = payload_type[name, position - 1, payload]
    }
}

function declare_fields(name,    position) {
    field_count[name] = 1 + random(3)
    for (position = 1; position <= field_count[name]; position++) {
        field_name[name, position] = take_name(field_words, name)
        field_type[name, position] = chance(15) ? type_with_itself(name) : pick_type(1)
        add_part(name, field_type[name, position])
    }
}

function type_with_itself(name,    form) {
    form = random(4)
    if (form == 0) {
        return "Option<Id<" name ">>"
    }
    if (form == 1) {
        return "Vec<" name ">"
    }
    if (form == 2) {
        return "Vec<Id<" name ">>"
    }
    return "Map<i64, " name ">"
}

function declare_refinement(name) {
    base[name] = pick_word("i64 i64 u8 u32 u64 Str")
    lowest[name] = pick_number("0 1 10")
    highest[name] = pick_number("50 100 200")
    add_part(name, base[name])
}

function put_declared_types(    position, is_reversed) {
    is_reversed = chance(50)
    for (position = 1; position <= declared_count; position++) {
        offer_wrong_declarations()
        put_declared_type(declared[is_reversed ? declared_count + 1 - position : position])
        put_empty_line()
    }
}

function put_declared_type(name) {
    start_line()
    put(chance(50) ? "pub " : "")
    if (form_of[name] == "refinement") {
        put_refinement(name)
        return
    }
    put(form_of[name] " " name " {")
    nesting++
    if (form_of[name] == "enum") {
        put_variants(name)
    } else {
        put_fields(name)
    }
    nesting--
    start_line()
    put("}")
}

function put_variants(name,    position, payload) {
    for (position = 1; position <= variant_count[name]; position++) {
        start_line()
        put(variant_name[name, position])
        for (payload = 1; payload <= payload_count[name, position]; payload++) {
            put(payload == 1 ? "(" : ", ")
            put_type(payload_type[name, position, payload])
        }
        put(payload_count[name, position] > 0 ? ")," : ",")
        offer_copied_line("E0204 variant")
    }
}

function put_fields(name,    position) {
    for (position = 1; position <= field_count[name]; position++) {
        start_line()
        put(field_name[name, position] ": ")
        put_type(field_type[name, position])
        put(",")
        offer_copied_line("E0204 field")
    }
}

function put_refinement(name) {
    put("type " name " = ")
    put(base[name])
    offer_change("E0225 base", piece_count, piece_count, pick_word("f64 bool Vec<i64> Option<Str>"))
    if (base[name] == "Str") {
        put(" where self.len() > 0")
    } else {
        put(" where self >= " lowest[name] " && self <= " highest[name])
    }
    offer_effect_in_a_condition("E0304 where")
}
