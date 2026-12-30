function declare_pair() {
    pair_position = 1 + random(function_count)
    first_of_pair = take_name(function_words, "module")
    second_of_pair = take_name(function_words, "module")
    effect_of_pair = imported_modules != "" && chance(60) ? pick_word(imported_modules) : ""
}

function put_pair(    is_first_public, uses_effect_first) {
    is_first_public = chance(50)
    uses_effect_first = chance(50)
    put_half_of_pair(-1, first_of_pair, second_of_pair, "== 0 ||", is_first_public, uses_effect_first)
    put_half_of_pair(-2, second_of_pair, first_of_pair, "!= 0 &&", !is_first_public, !uses_effect_first)
}

function put_half_of_pair(position, name, called, comparison, is_public, uses_effect) {
    begin_body(position, "bool")
    begin_sets(effect_of_pair, "")
    declare_local("number", "i64", 0, 0)
    use_local(local_count)
    put_specification()
    start_line()
    line_of_head[position] = line_count
    put(is_public ? "pub " : "")
    if (is_public) {
        offer_change_on_line("E0703 pair of functions", piece_count, piece_count, "", line_of_head[-1])
    }
    put("fn " name "(number: i64) -> bool {")
    nesting++
    if (uses_effect) {
        put_missing_effects()
        put_uses()
    }
    start_line()
    note_uses("needs", effect_of_pair, 0)
    put("return number " comparison " " called "(number - 1)")
    nesting--
    start_line()
    put("}")
    close_scope()
    put_empty_line()
}
