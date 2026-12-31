function put_match(type, is_known, purpose,    is_anchored, subject, arms, count, position, first_line, arm_line, is_needed, frozen, moment, continuing, raised_before) {
    first_line = line_count
    moment = use_count
    put("match ")
    subject = put_subject()
    frozen = freeze_locals_used_after(moment)
    put(" {")
    count = plan_arms(subject, arms)
    continuing = purpose == "guard" ? 1 + random(count) : 0
    nesting++
    for (position = 1; position <= count; position++) {
        start_line()
        arm_line = line_count
        raised_before = settled_names["fails"]
        put_arm(subject, arms[position], type, position == 1, position == continuing ? "nothing" : purpose, is_known || is_anchored)
        if (position == 1) {
            is_anchored = first_arm_is_anchored
        }
        is_needed = arms[count] != "_" || position == count
        if (is_needed && line_count == arm_line && (position > 1 || purpose != "value")) {
            if (!is_first_to_raise_its_error(subject, arms[position], raised_before)) {
                offer_removed_line(position == continuing ? "E0218 only arm that continues" : "E0218 arm", arm_line, first_line)
            }
        }
    }
    offer_added_line("E0706 arm", "_ => panic(\"never\"),")
    nesting--
    start_line()
    put("}")
    release_locals(frozen)
}

function is_first_to_raise_its_error(subject, word, raised_before,    error) {
    if (word !~ /^Err:/ || called_by(subject) in is_written) {
        return 0
    }
    error = substr(word, 5)
    return !has_word(raised_before, error) && has_word(settled_names["fails"], error)
}

function is_matchable(type) {
    if (is_outcome(type)) {
        return can_name_errors_of(called_by(type))
    }
    return is_finite(type) || is_integer(type) || type == "Str" || form_of[type] == "refinement"
}

function put_subject(    called, tries, place, type, local) {
    is_in_head = 1
    gather_places()
    type = declared[1]
    if (matchable_functions() != "" && chance(40)) {
        called = pick_word(matchable_functions())
        put("try ")
        offer_change("E0402 subject", piece_count, piece_count, "")
        put_call(called, 1, 1)
        type = "try " called
    } else {
        for (tries = 0; tries < 5 && place_count > 0; tries++) {
            place = 1 + random(place_count)
            if (is_matchable(place_type[place])) {
                break
            }
            place = 0
        }
        if (place > 0) {
            type = place_type[place]
            local = chance(20) ? movable_local(type) : 0
            if (local > 0) {
                put("move ")
                put_moved_local(local)
            } else {
                put_place(place)
            }
        } else {
            put_value(type, 1, 0, 0, 0)
        }
    }
    is_in_head = 0
    return type
}

function plan_arms(subject, arms,    words, count, position, planned, kept, shift, word) {
    count = split(patterns_of(subject), words, " ")
    shift = random(count)
    kept = count
    if (!is_finite(subject) || chance(25)) {
        kept = 1 + random(count - 1)
    }
    planned = 0
    for (position = 0; position < kept; position++) {
        word = words[1 + (position + shift) % count]
        if (position > 0 && chance(35) && can_stand_together(subject, arms[planned], word)) {
            arms[planned] = arms[planned] " " word
        } else {
            arms[++planned] = word
        }
    }
    if (kept < count || !is_finite(subject)) {
        arms[++planned] = "_"
    }
    return planned
}

function is_finite(subject) {
    return subject == "bool" || form_of[subject] == "enum" || is_outcome(subject) || is_generic(subject, "Option")
}

function matchable_functions(    count, position, functions, matchable) {
    matchable = ""
    count = split(fallible_functions(), functions, " ")
    for (position = 1; position <= count; position++) {
        if (can_name_errors_of(functions[position])) {
            matchable = matchable " " functions[position]
        }
    }
    return matchable
}

function patterns_of(subject,    patterns, position) {
    if (form_of[subject] == "enum") {
        patterns = ""
        for (position = 1; position <= variant_count[subject]; position++) {
            patterns = patterns " " variant_name[subject, position]
        }
        return patterns
    }
    if (is_outcome(subject)) {
        return "Ok " patterns_of_errors(function_errors[called_by(subject)])
    }
    if (is_generic(subject, "Option")) {
        return "Some None"
    }
    if (subject == "bool") {
        return "true false"
    }
    if (form_of[subject] == "refinement" && base[subject] != "Str") {
        return lowest[subject] " " (lowest[subject] + 1) " " highest[subject]
    }
    if (base_of(subject) == "Str") {
        return "\"a\" \"text\" \"\\n\" \"\\\\n\""
    }
    if (subject == "u8") {
        return "0 1 255 'a' '\\n' '0'"
    }
    return subject == "i64" ? "0 1 0x10 -1 1234567" : "0 1 42 4294967295"
}

function patterns_of_errors(errors,    count, position, words, patterns) {
    patterns = ""
    count = split(errors, words, " ")
    for (position = 1; position <= count; position++) {
        patterns = patterns " Err:" words[position]
    }
    return patterns
}

function payload_types_of(subject, word,    position, payload, types) {
    if (is_outcome(subject)) {
        return word == "Ok" ? function_result[called_by(subject)] : substr(word, 5)
    }
    if (is_generic(subject, "Option")) {
        return word == "Some" ? element_of(subject) : ""
    }
    if (form_of[subject] != "enum") {
        return ""
    }
    position = 1
    while (variant_name[subject, position] != word) {
        position++
    }
    types = ""
    for (payload = 1; payload <= payload_count[subject, position]; payload++) {
        types = types (payload == 1 ? "" : ";") payload_type[subject, position, payload]
    }
    return types
}

function can_stand_together(subject, words, word,    first) {
    split(words, first, " ")
    return !is_outcome(subject) && payload_types_of(subject, first[1]) == payload_types_of(subject, word)
}

function put_arm(subject, words, type, is_first, purpose, is_anchored,    alternatives, count, position, names, arm_line) {
    open_scope()
    arm_line = line_count
    count = split(words, alternatives, " ")
    for (position = 1; position <= count; position++) {
        put(position == 1 ? "" : " | ")
        put_pattern(subject, alternatives[position], names, position, count)
    }
    put(" => ")
    if (purpose == "return") {
        put("return ")
        put_expected("returned value", type, 1, 1, 0)
        put(",")
    } else if (purpose == "statement") {
        put_statement_arm()
    } else if (purpose == "guard") {
        put_jump()
        put(",")
    } else if (purpose == "nothing") {
        put("{},")
    } else {
        put_value_arm(type, is_first, is_anchored)
    }
    settle_names(first_local[scope_count], count, arm_line)
    close_scope()
}

function put_pattern(subject, word, names, alternative, alternative_count,    types, count, position) {
    if (word == "_") {
        put("_")
        return
    }
    if (form_of[subject] == "enum") {
        put(subject)
        offer_change("E0206 type of a pattern", piece_count, piece_count, "Unknown")
        put("." word)
        offer_change("E0208 variant of a pattern", piece_count, piece_count, ".UnknownVariant")
    } else if (is_outcome(subject)) {
        put_pattern_of_outcome(called_by(subject), word)
    } else {
        put(word)
        if (!is_finite(subject)) {
            offer_change("E0209 pattern", piece_count, piece_count, base_of(subject) == "Str" ? "1" : "\"text\"")
        }
    }
    count = split(payload_types_of(subject, word), types, ";")
    for (position = 1; position <= count; position++) {
        put(position == 1 ? "(" : ", ")
        if (alternative == 1) {
            names[position] = 0
            if (chance(80)) {
                declare_local(new_name(variable_words), types[position], 0, 0)
                names[position] = local_count
                pieces_of_name[local_count] = ""
            }
        }
        put(names[position] > 0 ? local_name[names[position]] : "_")
        if (names[position] > 0) {
            pieces_of_name[names[position]] = pieces_of_name[names[position]] " " piece_count
        } else if (alternative_count == 1 && word !~ /^Err:/) {
            offer_names_for_discard(piece_count)
        }
        if (word ~ /^Err:/) {
            put(": " types[position])
            mention_error(types[position])
            offer_change("E0219 error without a type", piece_count, piece_count, "")
            offer_change("E0206 type of an error", piece_count, piece_count, ": Unknown")
        }
    }
    if (count > 0) {
        put(")")
        offer_change("E0216 pattern", piece_count, piece_count, ", _)")
    } else if (is_finite(subject) && subject != "bool" && word != "Ok") {
        put("")
        offer_change("E0216 pattern", piece_count, piece_count, "(_)")
    }
}

function put_pattern_of_outcome(called, word) {
    if (word == "Ok") {
        put(function_result[called] == "" ? "Ok(_)" : "Ok")
    } else {
        put("Err")
        has_error_arms[called] = 1
    }
}

function offer_names_for_discard(position,    outer) {
    offer_change("E0703 name in a pattern", position, position, "unused_name")
    outer = pick_settled_local()
    if (outer > 0 && outer < first_local[scope_count] && local_name[outer] != "self") {
        offer_change("E0702 name in a pattern", position, position, local_name[outer])
    }
}

function settle_names(first, alternative_count, arm_line,    local, count, position, pieces) {
    for (local = first; local <= local_count; local++) {
        if (!(local in pieces_of_name)) {
            continue
        }
        count = split(pieces_of_name[local], pieces, " ")
        delete pieces_of_name[local]
        if (local_uses[local] > 0) {
            if (alternative_count > 1) {
                offer_change_on_line("E0219 name", pieces[count] + 0, pieces[count] + 0, "other_name", arm_line)
            }
            continue
        }
        for (position = 1; position <= count; position++) {
            piece[pieces[position]] = "_"
        }
        if (alternative_count == 1) {
            offer_names_for_discard(pieces[1] + 0)
        }
    }
}

function put_value_arm(type, is_first, is_anchored) {
    if (!is_first && chance(15)) {
        put_jump()
        put(",")
    } else if (chance(20) && nesting < 4) {
        put("{")
        nesting++
        put_statements(1)
        put_uses()
        start_line()
        put_arm_value(type, is_first, is_anchored)
        nesting--
        start_line()
        put("},")
    } else {
        put_arm_value(type, is_first, is_anchored)
        put(",")
    }
}

function put_arm_value(type, is_first, is_anchored) {
    if (is_first && !is_anchored) {
        first_arm_is_anchored = put_anchor(type, 1, 1, 0)
    } else {
        first_arm_is_anchored = is_anchored
        put_beside("arm", type, 1, 1, 0, is_anchored)
    }
}

function put_statement_arm(    functions) {
    gather_places()
    functions = callable_functions("")
    if (functions != "" && chance(30)) {
        put_call(pick_word(functions), 1, 0)
        put(",")
    } else if (chance(10)) {
        put("{},")
    } else {
        put("{")
        nesting++
        put_statements(1 + random(2))
        put_uses()
        nesting--
        start_line()
        put("},")
    }
}
