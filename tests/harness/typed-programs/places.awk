function gather_places(    position) {
    place_count = 0
    for (position = 1; position <= visible_constant_count; position++) {
        add_place(constant_name[position], constant_type[position], 0, 0)
    }
    for (position = 1; position <= local_count; position++) {
        if (!local_is_moved[position] && !local_is_excluded[position]) {
            add_place(local_name[position], local_type[position], position, 2)
        }
    }
}

function add_place(text, type, local, depth,    position) {
    place_count++
    place_text[place_count] = text
    place_type[place_count] = type
    place_local[place_count] = local
    if (depth > 0 && local_shows_elements[local]) {
        add_element_place(text, type, local, depth - 1)
    }
    if (depth > 0 && form_of[type] == "struct") {
        for (position = 1; position <= field_count[type]; position++) {
            add_place(text "." field_name[type, position], field_type[type, position], local, depth - 1)
        }
    }
}

function add_element_place(text, type, local, depth) {
    if (is_generic(type, "Vec") || (is_generic(type, "Map") && key_of(type) == "i64")) {
        add_place(text "[0]", element_of(type), local, depth)
    } else if (is_generic(type, "Map") && key_of(type) == "Str") {
        add_place(text "[\"text\"]", element_of(type), local, depth)
    }
}

function is_mutable_place(place,    local) {
    local = place_local[place]
    return local > 0 && local_is_mutable[local] && local_freezes[local] == 0
}

function places_of(type, is_owned,    places, place) {
    places = ""
    if (is_owned && !is_copyable(type) && !is_clonable(type)) {
        return places
    }
    for (place = 1; place <= place_count; place++) {
        if (place_type[place] == type) {
            places = places " " place
        }
    }
    return places
}

function mutable_places_of(type,    places, place) {
    places = ""
    for (place = 1; place <= place_count; place++) {
        if (is_mutable_place(place) && (type == "" || place_type[place] == type)) {
            places = places " " place
        }
    }
    return places
}

function growing_places(    places, place, type) {
    places = ""
    for (place = 1; place <= place_count; place++) {
        type = place_type[place]
        if (is_mutable_place(place) && (type == "Str" || type ~ /^(Vec|Map|Pool)</)) {
            places = places " " place
        }
    }
    return places
}

function containers_of(type, is_owned,    places, place, container) {
    places = ""
    if (is_owned && !is_copyable(type) && !is_clonable(type)) {
        return places
    }
    for (place = 1; place <= place_count; place++) {
        container = place_type[place]
        if (can_be_indexed(container) && element_of(container) == type) {
            places = places " " place
        }
    }
    return places
}

function can_be_indexed(type) {
    if (is_generic(type, "Pool")) {
        return places_of("Id<" element_of(type) ">", 0) != ""
    }
    return is_generic(type, "Vec") || is_generic(type, "Map")
}

function printable_places(    places, place) {
    places = ""
    for (place = 1; place <= place_count; place++) {
        if (is_name_with_fields(place) && is_printable(place_type[place])) {
            places = places " " place
        }
    }
    return places
}

function is_name_with_fields(place) {
    return place_local[place] > 0 && index(place_text[place], "[") == 0
}

function outcomes_of(type,    places, place) {
    places = ""
    for (place = 1; is_copyable(type) && place <= place_count; place++) {
        if (is_outcome(place_type[place]) && function_result[called_by(place_type[place])] == type) {
            places = places " " place
        }
    }
    return places
}

function place_of_another_type(type,    place, tries) {
    for (tries = 0; tries < 5 && place_count > 0; tries++) {
        place = 1 + random(place_count)
        if (place_type[place] != type && has_settled_name(place_local[place])) {
            return place_text[place]
        }
    }
    return ""
}

function put_place(place) {
    put_known_place(place_text[place], place_type[place], place_local[place])
}

function put_known_place(text, type, local) {
    use_local(local)
    put_path(text, local > 0 ? "unknown_name" : "UNKNOWN_NAME")
    if (!is_in_constant && (is_number(type) || type == "bool" || is_declared(type))) {
        put("")
        offer_change("E0213 index", piece_count, piece_count, "[0]")
        if (!(("module", text) in is_taken)) {
            offer_change("E0214 value", piece_count, piece_count, "()")
        }
    }
}

function put_target(place,    uses) {
    uses = local_uses[place_local[place]]
    use_local(place_local[place])
    if (!local_is_parameter[place_local[place]]) {
        local_uses[place_local[place]] = uses
    }
    put_path(place_text[place], "unknown_name")
}

function put_path(path, unknown,    count, position, segments) {
    count = split(path, segments, ".")
    put(segments[1])
    offer_change("E0205 variable", piece_count, piece_count, unknown)
    for (position = 2; position <= count; position++) {
        put("." segments[position])
        offer_change("E0208 field", piece_count, piece_count, ".unknown_field")
    }
}
