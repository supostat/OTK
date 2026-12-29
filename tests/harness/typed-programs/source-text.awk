function forget_text() {
    line_count = 0
    piece_count = 0
    nesting = 0
}

function put(text) {
    piece[++piece_count] = text
}

function margin() {
    return substr("                                                ", 1, 4 * nesting)
}

function start_line() {
    first_piece[++line_count] = piece_count + 1
    put(margin())
}

function put_empty_line() {
    first_piece[++line_count] = piece_count + 1
    put("")
}

function text_of_pieces(first, last,    text, position) {
    text = ""
    for (position = first; position <= last; position++) {
        text = text piece[position]
    }
    return text
}

function text_of_line(line) {
    return text_of_pieces(first_piece[line], line == line_count ? piece_count : first_piece[line + 1] - 1)
}

function write_right_program(file,    line) {
    for (line = 1; line <= line_count; line++) {
        print text_of_line(line) > file
    }
    close(file)
}

function write_wrong_program(file,    line) {
    write_added_line(0, file)
    for (line = 1; line <= line_count; line++) {
        if (line != removed_line) {
            print text_of_line(line) (line == marked_line ? marker : "") > file
        }
        write_added_line(line, file)
    }
    close(file)
}

function write_added_line(line, file) {
    if (line == line_before_added) {
        print added_text (marked_line == "added" ? marker : "") > file
    }
}
