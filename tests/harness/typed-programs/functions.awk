function declare_functions(    position) {
    function_count = 4 + random(3)
    split("", is_called_by)
    split("", is_passed_on)
    split("", parameter_mode)
    split("", module_of_function)
    split("", is_written)
    for (position = 1; position <= function_count; position++) {
        declare_function(position)
    }
}

function declare_function(position,    parameter) {
    function_result[position] = chance(80) ? pick_type(1) : ""
    declare_sets(position)
    first_parameter[position] = 1
    parameter_count[position] = random(5)
    if (chance(35)) {
        declare_receiver(position)
        function_name[position] = take_name(method_words, "methods of " parameter_type[position, 0])
    } else {
        function_name[position] = take_name(function_words, "module")
    }
    split("", is_parameter_name)
    for (parameter = 1; parameter <= parameter_count[position]; parameter++) {
        declare_parameter(position, parameter)
    }
}

function declare_receiver(position) {
    first_parameter[position] = 0
    parameter_count[position] = random(4)
    parameter_type[position, 0] = declared[1 + random(declared_count)]
    parameter_name[position, 0] = "self"
    parameter_mode[position, 0] = chance(30) ? "mut" : ""
}

function declare_parameter(position, parameter,    name, type, previous, number, word) {
    type = pick_type(1)
    previous = parameter > 1 ? parameter_type[position, parameter - 1] : ""
    if (is_generic(previous, "Pool") && chance(70)) {
        type = "Id<" element_of(previous) ">"
    }
    parameter_type[position, parameter] = type
    parameter_mode[position, parameter] = pick_mode(position, parameter, type)
    if (parameter_mode[position, parameter] == "" && chance(8)) {
        parameter_name[position, parameter] = "_"
        return
    }
    word = pick_word(parameter_words)
    name = word
    for (number = 2; name in is_parameter_name; number++) {
        name = word "_" number
    }
    is_parameter_name[name] = 1
    parameter_name[position, parameter] = name
}

function pick_mode(position, parameter, type,    earlier) {
    if (chance(20) && !is_generic(type, "Id")) {
        for (earlier = 0; earlier < parameter; earlier++) {
            if (parameter_mode[position, earlier] == "mut") {
                return ""
            }
        }
        return first_parameter[position] == 0 ? "" : "mut"
    }
    return !is_copyable(type) && chance(20) ? "move" : ""
}

function put_function(position) {
    offer_wrong_declarations()
    begin_body(position, function_result[position])
    begin_sets(function_needs[position], function_errors[position])
    declare_parameters(position)
    put_specification()
    start_line()
    put("")
    visibility_piece[position] = piece_count
    visibility_line[position] = line_count
    line_of_head[position] = line_count
    put("fn ")
    put(function_name[position])
    put_parameters(position)
    if (current_result != "") {
        put(" -> ")
        put_type(current_result)
    }
    put(" {")
    nesting++
    put_body()
    nesting--
    start_line()
    put("}")
    offer_missing_returns()
    close_scope()
    put_empty_line()
    is_written[position] = 1
}

function begin_body(position, result) {
    forget_scopes()
    open_scope()
    current_function = position
    current_result = result
    is_in_test = position == 0
    loop_depth = 0
    is_in_endless_loop = 0
    return_line_count = 0
}

function declare_parameters(position,    parameter, mode) {
    for (parameter = first_parameter[position]; parameter <= parameter_count[position]; parameter++) {
        if (parameter_name[position, parameter] != "_") {
            mode = parameter_mode[position, parameter]
            declare_local(parameter_name[position, parameter], parameter_type[position, parameter], mode == "mut", mode == "move")
            local_is_parameter[local_count] = 1
        }
    }
}

function put_parameters(position,    parameter, local, mode) {
    local = 0
    for (parameter = first_parameter[position]; parameter <= parameter_count[position]; parameter++) {
        put(parameter == first_parameter[position] ? "(" : ", ")
        mode = parameter_mode[position, parameter]
        put(mode == "" ? "" : mode " ")
        put(parameter_name[position, parameter])
        if (parameter_name[position, parameter] != "_") {
            local_line[++local] = line_count
        }
        put(": ")
        if (parameter == 0) {
            put_type_of_self(parameter_type[position, 0])
        } else {
            put_type(parameter_type[position, parameter])
        }
    }
    put(parameter_count[position] < first_parameter[position] ? "()" : ")")
}

function put_type_of_self(type) {
    put(type)
    offer_change("E0206 type of self", piece_count, piece_count, "Unknown")
    offer_change("E0210 type of self", piece_count, piece_count, type "<Str>")
}

function put_body() {
    put_statements(1 + random(3))
    put_missing_failures()
    put_statements(random(3))
    put_missing_effects()
    put_uses()
    if (current_result != "") {
        put_end()
    }
}

function put_end(    form) {
    form = random(100)
    if (form < 60) {
        put_last_return()
    } else if (form < 75) {
        start_line()
        put("return ")
        put_match(current_result, 1, "value")
        offer_added_line("E0706 statement", "debug(1)")
    } else if (form < 85) {
        start_line()
        put_match(current_result, 1, "return")
    } else if (form < 95) {
        put_last_branches()
    } else {
        put_endless_loop()
    }
}

function put_last_return() {
    start_line()
    put("return ")
    put_initial_value("returned value", current_result, 1)
    offer_added_line("E0706 statement", "debug(1)")
    return_lines[++return_line_count] = line_count
}

function put_last_branches() {
    start_line()
    put("if ")
    put_head("condition")
    put_last_branch()
    put(" else")
    put_last_branch()
    offer_added_line("E0706 statement", "debug(1)")
}

function put_last_branch() {
    put(" {")
    nesting++
    open_scope()
    put_statements(random(2))
    put_uses()
    put_last_return()
    close_scope()
    nesting--
    start_line()
    put("}")
}

function put_endless_loop() {
    start_line()
    put("while true {")
    is_in_endless_loop = 1
    nesting++
    open_scope()
    put_statements(random(2))
    put_uses()
    start_line()
    put("if ")
    put_head("condition")
    put(" {")
    nesting++
    start_line()
    put_return(1)
    nesting--
    start_line()
    put("}")
    close_scope()
    nesting--
    start_line()
    put("}")
    offer_added_line("E0706 statement", "debug(1)")
}

function offer_missing_returns(    position) {
    for (position = 1; position <= return_line_count; position++) {
        if (text_of_line(return_lines[position]) ~ /^ *return /) {
            offer_removed_line("E0220 return", return_lines[position], line_count)
        }
    }
}

function put_test() {
    offer_wrong_declarations()
    begin_body(0, "")
    begin_sets(needs_of_test(), "")
    put_specification()
    start_line()
    line_of_head[0] = line_count
    put("test \"" pick_word("sizes words shapes") " are right\" {")
    nesting++
    if (has_memory_import) {
        put_use_of_memory()
    }
    put_statements(3 + random(3))
    put_missing_effects()
    put_uses_of_errors()
    put_uses()
    nesting--
    start_line()
    put("}")
    close_scope()
}

function settle_visibility(    position, name_piece) {
    split("", is_reached)
    is_reached[-2] = 1
    is_reached[-1] = 1
    is_reached[0] = 1
    for (position = 1; position <= function_count; position++) {
        if (!has_other_callers(position) || chance(50)) {
            is_reached[position] = 1
            piece[visibility_piece[position]] = "pub "
        }
    }
    reach_called_functions()
    for (position = 1; position <= function_count; position++) {
        if (!(position in is_reached)) {
            is_reached[position] = 1
            piece[visibility_piece[position]] = "pub "
            reach_called_functions()
        }
        if (has_other_callers(position)) {
            continue
        }
        offer_change_on_line("E0703 function", visibility_piece[position], visibility_piece[position], "", visibility_line[position])
        if (!((position, position) in is_called_by)) {
            name_piece = visibility_piece[position] + 2
            offer_change_on_line("E0701 function", name_piece, name_piece, "camelCase", visibility_line[position])
        }
    }
}

function has_other_callers(called,    caller) {
    for (caller = -2; caller <= function_count; caller++) {
        if (caller != called && (called, caller) in is_called_by) {
            return 1
        }
    }
    return 0
}

function reach_called_functions(    called, caller, is_changed) {
    do {
        is_changed = 0
        for (called = 1; called <= function_count; called++) {
            for (caller = -2; caller <= function_count; caller++) {
                if (!(called in is_reached) && caller in is_reached && (called, caller) in is_called_by) {
                    is_reached[called] = 1
                    is_changed = 1
                }
            }
        }
    } while (is_changed)
}
