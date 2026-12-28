function put_specification(    key_count, position, selected_keys) {
    if (!chance(50)) {
        return
    }
    selected_keys = 1 + random(15)
    key_count = 0
    for (position = 0; position < 4; position++) {
        key_count += bit(selected_keys, position)
    }
    put_prefix("@")
    put("spec")
    put_joint("(")
    if (key_count > 1) {
        finish_line()
        indentation++
    }
    if (bit(selected_keys, 0)) {
        put_name_set("needs", effects, effect_count)
        end_specification_key(--key_count)
    }
    if (bit(selected_keys, 1)) {
        put_name_set("fails", errors, error_count)
        end_specification_key(--key_count)
    }
    if (bit(selected_keys, 2)) {
        put_condition_set("requires")
        end_specification_key(--key_count)
    }
    if (bit(selected_keys, 3)) {
        put_condition_set("ensures")
        end_specification_key(--key_count)
    }
    indentation = 0
    put_attached(")")
    finish_line()
    line_end[token_count] = "required"
}

function bit(value, position) {
    while (position-- > 0) {
        value = int(value / 2)
    }
    return value % 2
}

function end_specification_key(remaining_keys) {
    end_item(remaining_keys == 0)
    if (indentation > 0) {
        finish_line()
    }
}

function put_name_set(key, sorted_names, size,    first, position) {
    put(key)
    put_attached(":")
    put("{")
    first = 1 + random(size)
    for (position = first; position < size; position++) {
        if (chance(50)) {
            put(sorted_names[position])
            end_item(0)
        }
    }
    put(sorted_names[size])
    end_item(1)
    put("}")
}

function put_condition_set(key,    count, position) {
    put(key)
    put_attached(":")
    count = 1 + random(3)
    if (count == 1) {
        put("{")
        put_operation(2, LOOSEST_LEVEL, 0)
        end_item(1)
        put("}")
        return
    }
    open_lines()
    for (position = 1; position <= count; position++) {
        put_operation(2, LOOSEST_LEVEL, 0)
        end_item_line(position == count)
    }
    close_lines()
}
