function forget_sets() {
    split("", line_of_first_use)
    split("", line_of_set)
    split("", line_of_block)
    split("", has_error_arms)
}

function offer_wrong_sets(    position) {
    for (position = -2; position <= function_count; position++) {
        offer_taken_names("E0301", position, "needs", needs_of(position))
        offer_wrong_needs(position, needs_of(position))
        offer_wrong_fails(position, errors_of(position))
    }
}

function needs_of(position) {
    return position < 0 ? effect_of_pair : position == 0 ? current_needs : function_needs[position]
}

function errors_of(position) {
    return position < 1 ? "" : function_errors[position]
}

function offer_wrong_needs(position, needs,    unused) {
    offer_unknown_effects(position, needs)
    offer_added_name("E0302 added effect", position, "needs", pick_word("network files stdin"))
    offer_repeated_name("E0303 repeated effect", position, "needs", needs)
    if (!has_callers_outside(position)) {
        unused = words_missing_in(needs, "env fs io net proc rand time")
        offer_added_name("E0303 unused effect", position, "needs", pick_word(unused))
    }
}

function offer_unknown_effects(position, needs,    count, place, names) {
    count = split(needs, names, " ")
    for (place = 1; place <= count; place++) {
        offer_change_in_set("E0302 effect", position, "needs", place, "un" names[place])
    }
}

function offer_wrong_fails(position, errors,    unused) {
    offer_repeated_name("E0403 repeated error", position, "fails", errors)
    offer_taken_names("E0401", position, "fails", errors)
    if (can_have_other_errors(position, errors)) {
        unused = words_missing_in(errors, declared[1] " " declared[2] " Str i64")
        offer_added_name("E0403 unused error", position, "fails", pick_word(unused))
    }
}

function can_have_other_errors(position, errors) {
    if (has_callers_outside(position) || position in has_error_arms) {
        return 0
    }
    return errors != "" || !((position, position) in is_called_by)
}

function has_callers_outside(position) {
    return position < 0 || has_other_callers(position)
}

function offer_taken_names(code, position, key, names,    count, place, words) {
    count = split(names, words, " ")
    for (place = 1; place <= count; place++) {
        if (is_mentioned_elsewhere(words[place])) {
            offer_taken_name(code, position, key, place, count, line_of_first_use[position, key, words[place]])
        }
    }
}

function is_mentioned_elsewhere(name) {
    return !is_error_of_library(name) || mentions_of_error[name] > 1
}

function offer_taken_name(code, position, key, place, count, line,    first) {
    if (count == 1) {
        offer_removed_line(code (block_is_long[position] ? " taken key" : " taken block"), line_of_set[position, key], line)
        return
    }
    first = piece_of_name[position, key, place]
    if (place == count) {
        first--
    }
    offer_change_on_line(code " taken name", first, first + 1, "", line)
}

function offer_change_in_set(kind, position, key, place, text,    changed) {
    changed = piece_of_name[position, key, place]
    offer_change_on_line(kind, changed, changed, text, line_of_set[position, key])
}

function offer_repeated_name(kind, position, key, names,    count, words) {
    count = split(names, words, " ")
    if (count > 0) {
        offer_change_in_set(kind, position, key, count, words[count] ", " words[1 + random(count)])
    }
}

function offer_added_name(kind, position, key, name,    count, names, set) {
    set = key ": { " name " }"
    if ((position, key) in line_of_set) {
        count = split(key == "needs" ? needs_of(position) : errors_of(position), names, " ")
        offer_change_in_set(kind " as name", position, key, count, names[count] ", " name)
    } else if (!(position in line_of_block)) {
        offer_line_after(kind " as block", line_of_head[position] - 1, "@spec(" set ")")
    } else if (block_is_long[position]) {
        offer_line_after(kind " as key", line_before_key(position, key), "    " set ",")
    } else if (has_needs_before(position, key)) {
        offer_change_on_line(kind " as second key", closing_of_block[position], closing_of_block[position], ", " set ")", line_of_block[position])
    } else {
        kind = kind (lone_key_is_long[position] ? " before a long key" : " as second key")
        offer_change_on_line(kind, opening_of_block[position], opening_of_block[position], "@spec(" set ", ", line_of_block[position])
    }
}

function has_needs_before(position, key) {
    return key == "fails" && (position, "needs") in line_of_set
}

function line_before_key(position, key) {
    return has_needs_before(position, key) ? line_of_set[position, "needs"] : line_of_block[position]
}

function offer_effect_in_a_condition(kind) {
    if (imported_modules != "") {
        put("")
        offer_change(kind, piece_count, piece_count, " && " condition_with_effect[pick_word(imported_modules)])
    }
}

function offer_wrong_calls_of_library(    module, missing) {
    missing = words_missing_in(current_needs, imported_modules)
    if (is_in_test && missing != "") {
        offer_added_line("E0301 call in a test", "debug(" condition_with_effect[pick_word(missing)] ")")
    }
    module = current_needs == "" ? "" : pick_word(current_needs)
    if (module in call_that_can_fail) {
        offer_added_line("E0402 call of the library", "let _ = " call_that_can_fail[module])
        if (!is_in_test && !has_word(current_errors, error_of_module[module])) {
            offer_added_line("E0401 call of the library", "let _ = " call_that_can_fail[module] "?")
        }
    }
}
