function forget_offers() {
    offer_count = 0
    split("", kinds_of_group)
    split("", offers_of_kind)
}

function add_offer(kind, action, line,    code) {
    code = substr(kind, 1, 5)
    offer_count++
    if (!(kind in offers_of_kind)) {
        kinds_of_group[code] = kinds_of_group[code] "," kind
        kinds_of_group[kind] = "," kind
    }
    offers_of_kind[kind] = offers_of_kind[kind] " " offer_count
    offered_action[offer_count] = action
    offered_marked_line[offer_count] = line
}

function offer_change(kind, first, last, text) {
    if (first < first_piece[line_count]) {
        return
    }
    add_offer(kind, "change", line_count)
    offered_first[offer_count] = first
    offered_last[offer_count] = last
    offered_text[offer_count] = text
}

function offer_change_on_line(kind, first, last, text, line) {
    add_offer(kind, "change", line)
    offered_first[offer_count] = first
    offered_last[offer_count] = last
    offered_text[offer_count] = text
}

function offer_added_line(kind, text) {
    offer_line_after(kind, line_count, margin() text)
}

function offer_line_after(kind, line, text) {
    add_offer(kind, "add", "added")
    offered_line[offer_count] = line
    offered_text[offer_count] = text
}

function offer_copied_line(kind) {
    offer_line_after(kind, line_count, text_of_line(line_count))
}

function offer_removed_line(kind, line, line_of_error) {
    add_offer(kind, "remove", line_of_error)
    offered_line[offer_count] = line
}

function prepare_groups() {
    group_count = split("E0201,E0202,E0204,E0205,E0206,E0206 type of self,E0208,E0209,E0209 prefix,E0210," \
        "E0210 type of self,E0211,E0212,E0213,E0214,E0215,E0216,E0217,E0218,E0218 only arm that continues,E0219," \
        "E0220,E0221,E0222,E0223,E0224,E0225,E0301,E0301 taken block,E0301 taken key,E0301 taken name,E0302,E0303," \
        "E0303 unused effect as block,E0303 unused effect as key,E0303 unused effect as name," \
        "E0303 unused effect as second key,E0303 unused effect before a long key,E0304,E0401,E0401 taken block," \
        "E0401 taken key,E0401 taken name,E0402,E0403,E0403 unused error as block,E0403 unused error as key," \
        "E0403 unused error as name,E0403 unused error as second key,E0403 unused error before a long key," \
        "E0403 unused error of a call with a mark as name,E0404,E0404 built-in method,E0405,E0701,E0702,E0703," \
        "E0703 import,E0703 import of a type,E0703 pair of functions,E0704,E0705,E0706", groups, ",")
}

function rarest_group(    position, rarest) {
    rarest = 0
    for (position = 1; position <= group_count; position++) {
        if (groups[position] in kinds_of_group && (rarest == 0 || planted_count[position] < planted_count[rarest])) {
            rarest = position
        }
    }
    planted_count[rarest]++
    return groups[rarest]
}

function plant_error(    group, kinds, count, offer) {
    group = rarest_group()
    count = split(substr(kinds_of_group[group], 2), kinds, ",")
    offer = pick_word(offers_of_kind[pick(kinds, count)])
    marker = " // expect-error: " substr(group, 1, 5)
    marked_line = offered_marked_line[offer]
    removed_line = 0
    line_before_added = -1
    if (offered_action[offer] == "change") {
        replace_pieces(offered_first[offer], offered_last[offer], offered_text[offer])
    } else if (offered_action[offer] == "add") {
        line_before_added = offered_line[offer]
        added_text = offered_text[offer]
    } else {
        removed_line = offered_line[offer]
    }
}

function replace_pieces(first, last, text,    position) {
    piece[first] = text
    for (position = first + 1; position <= last; position++) {
        piece[position] = ""
    }
}
