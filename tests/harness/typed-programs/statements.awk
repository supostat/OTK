function put_statements(count,    position) {
    for (position = 1; position <= count; position++) {
        if (chance(30)) {
            offer_wrong_statements()
        }
        gather_places()
        put_statement(pick_word(statement_forms()))
    }
}

function statement_forms(    forms) {
    forms = "declaration declaration declaration declaration debug assertion discard"
    if (mutable_places_of("") != "") {
        forms = forms " assignment assignment"
    }
    if (growing_places() != "") {
        forms = forms " change change change change"
    }
    if (callable_functions("") != "") {
        forms = forms " call call"
    }
    if (fallible_functions() != "") {
        forms = forms " outcome"
    }
    if (nesting < 4) {
        forms = forms " branch branch loop loop match exit guard"
    }
    return forms
}

function put_statement(form) {
    if (form == "assignment") {
        put_assignment(pick_word(mutable_places_of("")))
    } else if (form == "change") {
        put_change(pick_word(growing_places()))
    } else if (form == "call") {
        start_line()
        put_call(pick_word(callable_functions("")), 2, 0)
    } else if (form == "outcome") {
        put_outcome(pick_word(fallible_functions()))
    } else if (form == "branch") {
        put_branch()
    } else if (form == "loop") {
        put_loop()
    } else if (form == "match") {
        start_line()
        put_match("", 1, "statement")
    } else if (form == "exit") {
        put_exit()
    } else if (form == "guard") {
        start_line()
        put_match("", 1, "guard")
        put_statement("debug")
    } else if (form == "debug") {
        start_line()
        put("debug(")
        put_value(pick_type(1), 2, 0, 0, 0)
        put(")")
    } else if (form == "assertion") {
        start_line()
        put("assert ")
        put_expected("asserted value", "bool", 2, 0, 0)
    } else if (form == "discard") {
        start_line()
        put("let _ = ")
        offer_change("E0704 value", piece_count, piece_count, "")
        put_value(pick_type(1), 2, 1, 0, 0)
    } else {
        put_declaration()
    }
}

function put_declaration(    name, type, is_variable, first, first_line, first_of_value) {
    start_line()
    first_line = line_count
    is_variable = chance(50)
    type = pick_type(2)
    name = new_name(variable_words)
    put(is_variable ? "var " : "let ")
    put(name)
    if (chance(50)) {
        put(": ")
        first = piece_count
        put_type(type)
        put(" = ")
        first_of_value = piece_count + 1
        put_initial_value("initial value", type, 1)
        offer_missing_type(first)
    } else {
        put(" = ")
        first_of_value = piece_count + 1
        put_initial_value("initial value", type, 0)
    }
    offer_needless_try(first_of_value)
    declare_local(name, type, is_variable, 1)
    local_line[local_count] = first_line
}

function put_outcome(called,    name) {
    start_line()
    name = new_name(variable_words)
    put("let " name " = ")
    put("try ")
    offer_change("E0402 variable", piece_count, piece_count, "")
    put_call(called, 2, 1)
    declare_local(name, "try " called, 0, 0)
}

function offer_missing_type(first,    value) {
    if (first < first_piece[line_count]) {
        return
    }
    value = text_of_pieces(first + 3, piece_count)
    if (value == "[]" || value == "None") {
        offer_change("E0212 variable", first, first + 1, "")
    }
}

function put_assignment(place,    type) {
    start_line()
    type = place_type[place]
    if (can_be_indexed(type) && can_be_inferred(element_of(type)) && chance(50)) {
        put_target(place)
        put_index(type, 1)
        type = element_of(type)
    } else {
        put_target(place)
    }
    put(" = ")
    put_initial_value("assigned value", type, 1)
}

function put_change(place,    type) {
    type = place_type[place]
    if (index(type, "<") > 0 && !can_be_made_without(place_local[place], element_of(type))) {
        put_assignment(place)
    } else if (is_generic(type, "Vec")) {
        put_change_of_vector(place, element_of(type))
    } else if (is_generic(type, "Map")) {
        put_insertion(place, type)
    } else if (is_generic(type, "Pool")) {
        start_line()
        put("let _ = ")
        offer_change("E0704 result", piece_count, piece_count, "")
        put_changed_place(place, "add", element_of(type), 2)
    } else {
        start_line()
        put_place(place)
        if (chance(50)) {
            put_method("push_str", "Str", 1)
        } else {
            put_method("push_byte", "u8", 1)
        }
    }
}

function can_be_made_without(local, type,    is_possible) {
    local_is_excluded[local]++
    gather_places()
    is_possible = can_be_inferred(type)
    local_is_excluded[local]--
    gather_places()
    return is_possible
}

function put_change_of_vector(place, element,    first) {
    start_line()
    if (is_sortable(element) && chance(60)) {
        put_place(place)
        put_method("sort", "", 0)
        return
    }
    if (chance(40)) {
        put("let _ = ")
        offer_change("E0704 result", piece_count, piece_count, "")
        put_place(place)
        put_method("pop", "", 0)
        return
    }
    first = piece_count + 1
    put_changed_place(place, "push", element, 2)
    if (!is_sortable(element)) {
        offer_change("E0213 method", first, piece_count, place_name(first) ".sort()")
    }
}

function place_name(first,    text) {
    text = text_of_pieces(first, piece_count)
    return substr(text, 1, index(text, ".push(") - 1)
}

function put_insertion(place, type,    local) {
    local = place_local[place]
    start_line()
    put_place(place)
    local_is_excluded[local]++
    put(".insert(")
    put_moved_argument(key_of(type), 1)
    put(", ")
    put_moved_argument(element_of(type), 1)
    put(")")
    local_is_excluded[local]--
}

function put_block(count, ending) {
    put(" {")
    nesting++
    put_statements(count)
    put_uses()
    if (ending == "jump") {
        start_line()
        put_jump()
        offer_added_line("E0706 statement", "debug(1)")
    }
    nesting--
    start_line()
    put("}")
}

function put_branch() {
    start_line()
    put("if ")
    put_head("condition")
    put_scoped_block(1 + random(2), "")
    if (chance(20)) {
        put(" else if ")
        put_head("condition")
        put_scoped_block(1, "")
    }
    if (chance(50)) {
        put(" else")
        put_scoped_block(1, "")
    }
}

function put_scoped_block(count, ending) {
    open_scope()
    put_block(count, ending)
    close_scope()
}

function put_exit() {
    start_line()
    put("if ")
    put_head("condition")
    put_scoped_block(random(2), "jump")
}

function put_jump(    forms) {
    forms = "panic"
    if (loop_depth > 0) {
        forms = forms " break break continue continue"
    }
    if (!is_in_test) {
        forms = forms " return return return"
    }
    if (current_errors != "") {
        forms = forms " fail fail"
    }
    forms = pick_word(forms)
    if (forms == "panic") {
        put("panic(")
        put_expected("message", "Str", 1, 0, 0)
        put(")")
    } else if (forms == "return") {
        put_return(1)
    } else if (forms == "fail") {
        put_failure(pick_word(current_errors))
    } else {
        put(forms)
    }
}

function put_return(depth) {
    put("return")
    if (current_result == "") {
        put("")
        offer_change("E0209 returned value without a result", piece_count, piece_count, " 1")
        return
    }
    put(" ")
    put_expected("returned value", current_result, depth, 1, 0)
}

function put_loop(    form) {
    form = random(10)
    loop_depth++
    if (form < 3) {
        put_loop_with_condition()
    } else if (form < 6) {
        put_loop_over_numbers()
    } else {
        put_loop_over_collection()
    }
    loop_depth--
}

function put_loop_with_condition() {
    start_line()
    put("while ")
    is_in_head = 1
    is_repeated++
    gather_places()
    put_form(pick_word("by_order by_equality question"), "bool", 1, 0, 0, 0)
    is_repeated--
    is_in_head = 0
    put_scoped_block(1 + random(2), "")
}

function put_loop_over_numbers(    type, name, is_anchored) {
    start_line()
    name = new_name(variable_words)
    type = pick_word("i64 i64 i64 u8 u32 u64")
    put("for " name " in ")
    is_in_head = 1
    if (chance(60)) {
        put_literal(type, SUM_LEVEL)
        put("..")
        put_value(type, 1, 0, 0, SUM_LEVEL)
    } else {
        is_anchored = put_anchor(type, 1, 0, SUM_LEVEL)
        put("..")
        put_beside("end of a range", type, 1, 0, SUM_LEVEL, is_anchored)
    }
    is_in_head = 0
    put_loop_body(name, type)
}

function put_loop_over_collection(    name, type, place, moment, frozen, first) {
    start_line()
    name = new_name(variable_words)
    put("for " name " in ")
    moment = use_count
    is_in_head = 1
    place = pick_collection()
    first = piece_count + 1
    if (place > 0) {
        type = place_type[place]
        put_place(place)
    } else {
        type = "Vec<" pick_type(0) ">"
        put_value(type, 1, 0, 0, 0)
    }
    offer_change("E0213 loop", first, piece_count, pick_word("5 \"text\" true"))
    is_in_head = 0
    frozen = freeze_locals_used_after(moment)
    put_loop_body(name, is_generic(type, "Map") ? key_of(type) : element_of(type))
    release_locals(frozen)
}

function pick_collection(    tries, place) {
    gather_places()
    for (tries = 0; tries < 8 && place_count > 0; tries++) {
        place = 1 + random(place_count)
        if (is_generic(place_type[place], "Vec") || is_generic(place_type[place], "Map")) {
            return place
        }
    }
    return 0
}

function put_loop_body(name, type) {
    open_scope()
    declare_local(name, type, 0, 0)
    put_block(1 + random(2), "")
    close_scope()
}

function offer_wrong_statements(    position, name) {
    offer_added_line("E0701 variable", "let camelCase = 1")
    offer_added_line("E0703 variable", pick_word("let var") " unused_name = 1")
    offer_added_line("E0704 value", pick_word("1 \"text\" [1] 1==1 -1 !true Some(1)"))
    offer_added_line("E0212 variable", "let unused_name = " pick_word("[] None"))
    offer_added_line("E0215 type", "debug(" declared[1 + random(declared_count)] ")")
    offer_added_line("E0205 variable", "unknown_name = 1")
    offer_added_line("E0206 variable", "let unused_name: Unknown = " pick_word("1 [] None"))
    if (loop_depth == 0 && !is_in_endless_loop) {
        offer_added_line("E0223 jump", "if 1 < 2 { " pick_word("break continue") " }")
    }
    offer_added_line("E0401 fail", "if 1 < 2 { fail \"text\" }")
    offer_added_line("E0404 value", "let _ = " pick_word("Some(1)? \"text\".len()? [Some(\"text\")?]"))
    offer_added_line("E0404 try", "let _ = try " pick_word("Some(1) \"text\".len() Str.new()"))
    offer_added_line("E0405 value", "let _ = " pick_word("1? \"text\"[0]? [true?]"))
    offer_added_line("E0405 try", "let _ = try " pick_word("1 \"text\"[0] \"text\".len()==4"))
    offer_wrong_calls_of_library()
    position = pick_settled_local()
    if (position > 0) {
        name = local_name[position]
        offer_added_line("E0704 variable", name)
        if (name != "self") {
            offer_added_line("E0702 variable", "let " name " = 1")
            offer_added_line("E0702 loop", "for " name " in 0..3 {}")
        }
    }
    name = function_name[1 + random(function_count)]
    if (("module", name) in is_taken && !is_visible(name)) {
        offer_added_line("E0215 function", "debug(" name ")")
    }
}
