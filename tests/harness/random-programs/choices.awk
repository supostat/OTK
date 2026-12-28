function random(bound) {
    random_state = (random_state * 48271) % 2147483647
    return random_state % bound
}

function chance(percent) {
    return random(100) < percent
}

function pick(list, size) {
    return list[1 + random(size)]
}

function pick_word(line,    size, words) {
    size = split(line, words, " ")
    return pick(words, size)
}

function pick_number(line) {
    return pick_word(line) + 0
}
