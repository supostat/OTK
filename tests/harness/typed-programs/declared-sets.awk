function declare_sets(position) {
    function_needs[position] = chance(50) ? some_words_of(imported_modules, 60) : ""
    function_errors[position] = position == 1 || chance(30) ? pick_errors(function_needs[position]) : ""
}

function some_words_of(list, percent,    count, position, words, chosen) {
    chosen = ""
    count = split(list, words, " ")
    for (position = 1; position <= count; position++) {
        if (chance(percent)) {
            chosen = chosen " " words[position]
        }
    }
    return chosen
}

function pick_errors(needs,    errors, count, position, modules) {
    errors = with_sorted_word("", declared[chance(60) ? 1 : 1 + random(declared_count)])
    if (chance(30)) {
        errors = with_sorted_word(errors, declared[1 + random(declared_count)])
    }
    count = split(needs, modules, " ")
    for (position = 1; position <= count; position++) {
        if (modules[position] in error_of_module && has_word(imported_errors, error_of_module[modules[position]]) && chance(60)) {
            errors = with_sorted_word(errors, error_of_module[modules[position]])
        }
    }
    return errors
}

function needs_of_test(    count, position, modules, needs) {
    needs = ""
    count = split(imported_modules, modules, " ")
    for (position = 1; position <= count; position++) {
        if (!is_needed_by_functions(modules[position]) || chance(50)) {
            needs = needs " " modules[position]
        }
    }
    return needs
}

function is_needed_by_functions(module,    position) {
    for (position = 1; position <= function_count; position++) {
        if (has_word(function_needs[position], module)) {
            return 1
        }
    }
    return 0
}

function begin_sets(needs, errors) {
    current_needs = needs
    current_errors = errors
    settled_names["needs"] = ""
    settled_names["fails"] = ""
}

function note_uses(key, names, is_settled,    count, position, words) {
    count = split(names, words, " ")
    for (position = 1; position <= count; position++) {
        if (!((current_function, key, words[position]) in line_of_first_use)) {
            line_of_first_use[current_function, key, words[position]] = line_count
        }
        if (is_settled) {
            settled_names[key] = settled_names[key] " " words[position]
        }
    }
}

function put_missing_failures(    count, position, errors) {
    count = split(words_missing_in(settled_names["fails"], current_errors), errors, " ")
    for (position = 1; position <= count; position++) {
        put_failure_in_a_branch(errors[position])
    }
}

function put_failure_in_a_branch(error) {
    start_line()
    put("if ")
    put_head("condition")
    put(" {")
    nesting++
    start_line()
    put_failure(error)
    offer_added_line("E0706 statement", "debug(1)")
    nesting--
    start_line()
    put("}")
}

function put_failure(error) {
    note_uses("fails", error, 1)
    put("fail ")
    put_value(error, 1, 1, 0, 0)
}

function put_missing_effects(    count, position, modules) {
    count = split(words_missing_in(settled_names["needs"], current_needs), modules, " ")
    for (position = 1; position <= count; position++) {
        put_use_of_module(modules[position])
    }
}

function put_use_of_module(module,    called, name) {
    gather_places()
    called = pick_word(functions_of_library(module))
    if (!can_pass_errors_of(called)) {
        put_outcome(called)
        return
    }
    start_line()
    if (function_result[called] == "") {
        put_call(called, 1, 0)
        return
    }
    name = new_name(variable_words)
    put("let " name " = ")
    put_call(called, 1, 0)
    declare_local(name, function_result[called], 0, 1)
}

function functions_of_library(module,    position, functions) {
    functions = ""
    for (position = function_count + 1; position <= callable_count; position++) {
        if (module_of_function[position] == module) {
            functions = functions " " position
        }
    }
    return functions
}
