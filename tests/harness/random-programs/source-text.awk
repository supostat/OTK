function write_program(file,    output, position) {
    comment_count = 0
    open_delimiters = ""
    comment_percent = pick_number("0 3 10 30")
    line_break_percent = pick_number("0 5 20 50")
    irregular_blanks_percent = pick_number("0 10 50")
    output = extra_lines()
    for (position = 1; position < token_count; position++) {
        output = output token[position]
        output = output text_after(position)
    }
    output = output token[token_count]
    if (!chance(10)) {
        output = output line_break(token_count)
    }
    printf "%s", output > file
    close(file)
}

function text_after(position) {
    track_delimiter(token[position])
    if (requires_line_break(position)) {
        return line_break(position)
    }
    if (allows_line_break(position) && chance(line_break_percent)) {
        return line_break(position)
    }
    return blanks(position)
}

function track_delimiter(word) {
    if (word ~ /^[([{]$/) {
        open_delimiters = open_delimiters word
    } else if (word ~ /^[])}]$/) {
        open_delimiters = substr(open_delimiters, 1, length(open_delimiters) - 1)
    }
}

function is_documentation(word) {
    return word ~ /^\/\/\//
}

function requires_line_break(position) {
    return line_end[position] == "required" || is_documentation(token[position + 1])
}

function allows_line_break(position) {
    return open_delimiters ~ /[([]$/ || hides_line_end[position] || line_end[position] == "allowed" || token[position + 1] == "."
}

function line_break(position,    result) {
    result = ""
    if (!is_documentation(token[position]) && chance(comment_percent)) {
        if (token[position] == "/" || chance(70)) {
            result = " "
        }
        result = result comment()
    }
    result = result end_of_line()
    result = result extra_lines()
    return result margin()
}

function extra_lines(    result) {
    result = ""
    while (chance(20)) {
        result = result margin()
        if (chance(2 * comment_percent)) {
            result = result comment()
        }
        result = result end_of_line()
    }
    return result
}

function end_of_line(    form) {
    form = random(100)
    if (form < 85) {
        return "\n"
    }
    if (form < 90) {
        return "\r\n"
    }
    if (form < 95) {
        return "  \n"
    }
    return "\t\n"
}

function margin(    form) {
    form = random(5)
    if (form == 0) {
        return "\t"
    }
    return substr("            ", 1, 4 * (form - 1))
}

function comment(    form) {
    comment_count++
    form = random(100)
    if (form < 40) {
        return "// comment " comment_count
    }
    if (form < 50) {
        return "//" comment_count
    }
    if (form < 60) {
        return "//// divider " comment_count " ////"
    }
    if (form < 70) {
        return "// it's \"" comment_count " // twice"
    }
    if (form < 75) {
        return "// жук " comment_count
    }
    if (form < 80) {
        return "//"
    }
    return "// " comment_count substr(stretch, 1, random(length(stretch)))
}

function blanks(position,    form, is_required, usual) {
    is_required = would_merge(token[position], token[position + 1])
    usual = is_required || !stands_directly_after_previous(position + 1) ? " " : ""
    if (!chance(irregular_blanks_percent)) {
        return usual
    }
    form = random(4)
    if (form == 0) {
        return "\t"
    }
    if (form == 1) {
        return "   "
    }
    return is_required ? " " : ""
}

function would_merge(left, right) {
    return left ~ /[A-Za-z0-9_]$/ && right ~ /^[A-Za-z0-9_]/ || left == ">" && right ~ /^=/
}
