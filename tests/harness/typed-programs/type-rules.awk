function is_integer(type) {
    return type == "i64" || type == "u8" || type == "u32" || type == "u64"
}

function is_number(type) {
    return is_integer(type) || type == "f64"
}

function is_generic(type, name) {
    return index(type, name "<") == 1
}

function arguments_of(type,    start) {
    start = index(type, "<") + 1
    return substr(type, start, length(type) - start)
}

function key_of(type,    inner) {
    inner = arguments_of(type)
    return substr(inner, 1, index(inner, ", ") - 1)
}

function element_of(type,    inner) {
    inner = arguments_of(type)
    return is_generic(type, "Map") ? substr(inner, index(inner, ", ") + 2) : inner
}

function is_declared(type) {
    return type in has_copyable_parts
}

function is_copyable(type) {
    if (is_declared(type)) {
        return has_copyable_parts[type]
    }
    return is_number(type) || type == "bool" || is_generic(type, "Id")
}

function holds(type, collection) {
    if (is_generic(type, collection)) {
        return 1
    }
    if (is_generic(type, "Id")) {
        return 0
    }
    if (index(type, "<") > 0) {
        return holds(element_of(type), collection)
    }
    return holds_collection[type, collection]
}

function is_clonable(type) {
    return !is_outcome(type) && !holds(type, "Map") && !holds(type, "Pool")
}

function is_comparable(type) {
    return !is_outcome(type) && !holds(type, "Pool")
}

function is_outcome(type) {
    return type ~ /^try /
}

function called_by(outcome) {
    return substr(outcome, 5)
}

function is_ordered(type) {
    return is_number(type) || type == "Str"
}

function is_sortable(type) {
    return is_integer(type) || type == "Str"
}

function is_printable(type) {
    return is_number(type) || type == "bool" || type == "Str"
}

function is_key(type) {
    if (is_declared(type)) {
        return has_key_parts[type]
    }
    return is_integer(type) || type == "bool" || type == "Str" || is_generic(type, "Id")
}

function base_of(type) {
    return form_of[type] == "refinement" ? base[type] : type
}

function pick_type(depth,    form) {
    form = random(100)
    if (form < 24 && depth > 0) {
        return pick_generic_type(depth)
    }
    if (form < 54 && declared_count > 0) {
        return declared[1 + random(declared_count)]
    }
    return pick_word("i64 i64 i64 u8 u32 u64 f64 bool bool Str Str")
}

function pick_generic_type(depth,    form) {
    form = random(10)
    if (form < 4) {
        return "Vec<" pick_type(depth - 1) ">"
    }
    if (form < 7) {
        return "Option<" pick_type(depth - 1) ">"
    }
    if (form < 9) {
        return "Map<" pick_key_type() ", " pick_type(depth - 1) ">"
    }
    return "Pool<" pick_type(depth - 1) ">"
}

function pick_key_type(    type) {
    type = pick_type(0)
    return is_key(type) ? type : "Str"
}

function put_type(type) {
    if (index(type, "<") > 0) {
        put_generic_type(type)
    } else {
        put_type_name(type)
        offer_change("E0210 arguments", piece_count, piece_count, type "<Str>")
    }
}

function put_type_name(type) {
    put(type)
    offer_change("E0206 type", piece_count, piece_count, "Unknown")
}

function put_generic_type(type,    name) {
    put_type_name(type)
    name = substr(type, 1, index(type, "<") - 1)
    offer_change("E0210 no arguments", piece_count, piece_count, name)
    offer_change("E0210 argument count", piece_count, piece_count, name "<i64, Str, bool>")
    offer_change("E0206 type argument", piece_count, piece_count, name "<" (name == "Map" ? key_of(type) ", " : "") "Unknown>")
}
