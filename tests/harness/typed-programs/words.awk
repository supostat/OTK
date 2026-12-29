function prepare_words() {
    variable_words = "count total number first last found word line share amount limit letter port rest result old size"
    parameter_words = "text source start width height depth from index value size count total"
    function_words = "total size_of find place count describe area first_of sum_of join_lines"
    method_words = "measure is_large with_size grow merged label"
    field_words = "name kind parts next price rows level"
    type_words = "Token Shape Place Order Item Color Report Ticket"
    variant_words = "Empty Full Word Circle Dot Open Closed Token"
    constant_words = "LIMIT MAX_DEPTH GREETING SMALLEST X1"
    OR_LEVEL = 1
    AND_LEVEL = 2
    COMPARISON_LEVEL = 3
    SUM_LEVEL = 4
    PRODUCT_LEVEL = 5
    PREFIX_LEVEL = 6
    POSTFIX_LEVEL = 7
}

function forget_names() {
    split("", is_taken)
}

function take_name(words, owner,    word, name, number) {
    word = pick_word(words)
    name = word
    for (number = 2; (owner, name) in is_taken; number++) {
        name = word number
    }
    is_taken[owner, name] = 1
    return name
}
