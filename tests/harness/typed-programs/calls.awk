function callable_functions(type,    functions, position) {
    functions = ""
    for (position = 1; position <= callable_count; position++) {
        if (function_result[position] == type && can_pass_errors_of(position) && can_call(position)) {
            functions = functions " " position
        }
    }
    return functions
}

function can_pass_errors_of(called) {
    return is_in_test || has_all_words(current_errors, function_errors[called])
}

function fallible_functions(    functions, position) {
    functions = ""
    for (position = 1; position <= callable_count; position++) {
        if (function_errors[position] != "" && can_call(position)) {
            functions = functions " " position
        }
    }
    return functions
}

function can_name_errors_of(called,    count, position, errors) {
    count = split(function_errors[called], errors, " ")
    for (position = 1; position <= count; position++) {
        if (is_error_of_library(errors[position]) && !has_word(imported_errors, errors[position])) {
            return 0
        }
    }
    return 1
}

function can_call(called,    position, type) {
    if (!has_all_words(current_needs, function_needs[called])) {
        return 0
    }
    for (position = first_parameter[called]; position <= parameter_count[called]; position++) {
        type = parameter_type[called, position]
        if (parameter_mode[called, position] == "mut") {
            if (mutable_places_of(type) == "") {
                return 0
            }
        } else if (is_generic(type, "Id") ? !has_plain_place(type) : position == 0 && places_of(type, 0) == "") {
            return 0
        }
    }
    return 1
}

function has_plain_place(type,    place) {
    for (place = 1; place <= place_count; place++) {
        if (place_type[place] == type && is_name_with_fields(place)) {
            return 1
        }
    }
    return 0
}

function put_call(called, depth, is_tried,    first, position, place, text, type, local, outer_is_in_head) {
    first = piece_count + 1
    text = ""
    local = 0
    for (position = first_parameter[called]; position <= parameter_count[called]; position++) {
        if (parameter_mode[called, position] == "mut") {
            type = parameter_type[called, position]
            place = pick_word(mutable_places_of(type))
            text = place_text[place]
            local = place_local[place]
        }
    }
    is_called_by[called, current_function] = 1
    if (first_parameter[called] == 0) {
        if (local > 0) {
            put_known_place(text, type, local)
        } else {
            put_place(pick_word(places_of(parameter_type[called, 0], 0)))
        }
        put("." function_name[called])
        offer_change("E0208 method", piece_count, piece_count, ".unknown_method")
    } else if (called in module_of_function) {
        put_function_of_library(called)
    } else {
        put(function_name[called])
        offer_change("E0205 function", piece_count, piece_count, "unknown_function")
        offer_called_variable()
    }
    note_uses_of_call(called, "needs", function_needs[called])
    outer_is_in_head = is_in_head
    is_in_head = 0
    if (local > 0) {
        local_is_excluded[local]++
    }
    put("(")
    for (position = 1; position <= parameter_count[called]; position++) {
        put_argument(called, position, depth, text, type, local)
    }
    put(")")
    offer_change("E0216 call", piece_count, piece_count, parameter_count[called] == 0 ? "1)" : ", 1)")
    if (local > 0) {
        local_is_excluded[local]--
    }
    is_in_head = outer_is_in_head
    put_mark(called, is_tried)
    first_piece_of_call = first
    last_piece_of_call = piece_count
    last_called = called
}

function offer_needless_try(first) {
    if (first_piece_of_call == first && last_piece_of_call == piece_count && function_errors[last_called] == "") {
        offer_change("E0404 variable", first - 1, first - 1, " = try ")
    }
}

function put_mark(called, is_tried) {
    if (function_errors[called] == "") {
        put("")
        offer_change("E0404 call", piece_count, piece_count, "?")
    } else if (!is_tried) {
        put("?")
        offer_change("E0402 call", piece_count, piece_count, "")
        offer_change("E0405 second mark", piece_count, piece_count, "??")
        note_uses_of_call(called, "fails", function_errors[called])
        if (!is_in_test && called != current_function) {
            is_passed_on[called] = 1
        }
    }
}

function note_uses_of_call(called, key, names) {
    if (called != current_function) {
        note_uses(key, names, called in is_written)
    }
}

function offer_called_variable(    position) {
    position = pick_settled_local()
    if (position > 0 && !(("module", local_name[position]) in is_taken)) {
        offer_change("E0214 function", piece_count, piece_count, local_name[position])
    }
}

function put_argument(called, position, depth, text, type, local,    first) {
    first = piece_count + 1
    put(position == 1 ? "" : ", ")
    put_label(called, position)
    if (parameter_mode[called, position] == "mut") {
        put("mut ")
        put_known_place(text, type, local)
    } else if (parameter_mode[called, position] == "move") {
        put_moved_argument(parameter_type[called, position], depth)
    } else {
        put_expected("argument", parameter_type[called, position], depth, 0, 0)
    }
    if (position == parameter_count[called]) {
        offer_change("E0216 argument", first, piece_count, "")
    }
}

function put_label(called, position) {
    if (parameter_count[called] >= 3 && position > 1 && parameter_name[called, position] != "_") {
        put(parameter_name[called, position] ": ")
        offer_change("E0705 missing label", piece_count, piece_count, "")
        offer_change("E0705 wrong label", piece_count, piece_count, "unknown_name: ")
    } else {
        put("")
        offer_change("E0705 label", piece_count, piece_count, "value: ")
    }
}
