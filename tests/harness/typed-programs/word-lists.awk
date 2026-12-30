function has_word(list, word) {
    return index(" " list " ", " " word " ") > 0
}

function has_all_words(list, words,    count, position, needed) {
    count = split(words, needed, " ")
    for (position = 1; position <= count; position++) {
        if (!has_word(list, needed[position])) {
            return 0
        }
    }
    return 1
}

function words_missing_in(list, words,    count, position, candidates, missing) {
    missing = ""
    count = split(words, candidates, " ")
    for (position = 1; position <= count; position++) {
        if (!has_word(list, candidates[position])) {
            missing = missing " " candidates[position]
        }
    }
    return missing
}

function with_sorted_word(list, word,    count, position, sorted, words, is_placed) {
    if (has_word(list, word)) {
        return list
    }
    sorted = ""
    is_placed = 0
    count = split(list, words, " ")
    for (position = 1; position <= count; position++) {
        if (!is_placed && word < words[position]) {
            sorted = sorted " " word
            is_placed = 1
        }
        sorted = sorted " " words[position]
    }
    return is_placed ? sorted : sorted " " word
}
