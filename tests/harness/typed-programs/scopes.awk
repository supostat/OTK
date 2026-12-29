function forget_scopes() {
    local_count = 0
    scope_count = 0
    use_count = 0
}

function open_scope() {
    first_local[++scope_count] = local_count + 1
}

function close_scope(    position) {
    for (position = first_local[scope_count]; position <= local_count; position++) {
        if (local_use_line[position] > 0 && local_uses[position] == 1) {
            offer_removed_line("E0703 variable", local_use_line[position], local_line[position])
        }
    }
    local_count = first_local[scope_count--] - 1
}

function declare_local(name, type, is_mutable, may_move) {
    local_count++
    local_name[local_count] = name
    local_type[local_count] = type
    local_is_mutable[local_count] = is_mutable
    local_may_move[local_count] = may_move
    local_line[local_count] = line_count
    local_is_parameter[local_count] = 0
    local_uses[local_count] = 0
    local_use_line[local_count] = 0
    local_last_use[local_count] = 0
    local_last_line[local_count] = 0
    local_is_moved[local_count] = 0
    local_freezes[local_count] = 0
    local_is_excluded[local_count] = 0
    local_shows_elements[local_count] = chance(40)
}

function is_visible(name,    position) {
    for (position = 1; position <= local_count; position++) {
        if (local_name[position] == name) {
            return 1
        }
    }
    return 0
}

function has_settled_name(position) {
    return !(position in pieces_of_name) || local_uses[position] > 0
}

function pick_settled_local(    position) {
    if (local_count == 0) {
        return 0
    }
    position = 1 + random(local_count)
    return has_settled_name(position) ? position : 0
}

function new_name(words,    word, name, number) {
    word = pick_word(words)
    name = word
    for (number = 2; is_visible(name); number++) {
        name = word "_" number
    }
    return name
}

function use_local(position) {
    if (position > 0) {
        local_uses[position]++
        local_last_use[position] = ++use_count
        local_last_line[position] = line_count
    }
}

function put_uses(    position) {
    for (position = first_local[scope_count]; position <= local_count; position++) {
        if (local_uses[position] == 0) {
            start_line()
            if (chance(30) && is_comparable(local_type[position])) {
                put("assert " local_name[position] " == " local_name[position])
            } else {
                put("debug(" local_name[position] ")")
            }
            use_local(position)
            local_use_line[position] = line_count
        }
    }
}

function freeze_locals_used_after(moment,    position, frozen) {
    frozen = ""
    for (position = 1; position <= local_count; position++) {
        if (local_last_use[position] > moment) {
            local_freezes[position]++
            frozen = frozen " " position
        }
    }
    return frozen
}

function release_locals(frozen,    count, position, positions) {
    count = split(frozen, positions, " ")
    for (position = 1; position <= count; position++) {
        local_freezes[positions[position]]--
    }
}

function movable_local(type,    position, found) {
    if (is_repeated || is_copyable(type)) {
        return 0
    }
    found = 0
    for (position = first_local[scope_count]; position <= local_count; position++) {
        if (local_type[position] == type && may_move_now(position)) {
            found = position
        }
    }
    return found
}

function may_move_now(position) {
    if (local_is_moved[position] || local_is_excluded[position] || local_freezes[position] > 0) {
        return 0
    }
    return local_may_move[position] && local_last_line[position] < line_count
}

function put_moved_local(position) {
    put(local_name[position])
    use_local(position)
    local_is_moved[position] = 1
}
