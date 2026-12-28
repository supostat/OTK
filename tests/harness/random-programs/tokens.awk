function put(word) {
    token[++token_count] = word
    columns[token_count] = length(word)
    follows_directly[token_count] = 0
    precedes_directly[token_count] = 0
    is_stretchable[token_count] = 0
    hides_line_end[token_count] = (word in cannot_end_statement)
    line_end[token_count] = ""
}

function put_attached(word) {
    put(word)
    follows_directly[token_count] = 1
}

function put_prefix(word) {
    put(word)
    precedes_directly[token_count] = 1
}

function put_joint(word) {
    put_attached(word)
    precedes_directly[token_count] = 1
}

function end_item(is_last) {
    if (!is_last || chance(40)) {
        put_attached(",")
    } else {
        line_end[token_count] = "allowed"
    }
}

function end_item_line(is_last) {
    end_item(is_last)
    finish_line()
}

function open_lines() {
    put("{")
    finish_line()
    indentation++
}

function close_lines() {
    indentation--
    put("}")
}

function put_empty_body() {
    put_prefix("{")
    put("}")
}

function finish_line(    missing, position) {
    if (chance(70)) {
        missing = 94 + random(12)
        missing -= width_of_unfinished_line()
        if (missing > 0 && missing <= length(stretch)) {
            position = line_start + random(token_count - line_start + 1)
            while (position <= token_count && !is_stretchable[position]) {
                position++
            }
            if (position <= token_count) {
                token[position] = token[position] substr(stretch, 1, missing)
                columns[position] += missing
            }
        }
    }
    line_start = token_count + 1
}

function width_of_unfinished_line(    position, width) {
    width = 4 * indentation
    for (position = line_start; position <= token_count; position++) {
        width += columns[position]
        if (position > line_start && !stands_directly_after_previous(position)) {
            width++
        }
    }
    return width
}

function stands_directly_after_previous(position) {
    return follows_directly[position] || precedes_directly[position - 1]
}
