function prepare_standard_functions() {
    standard_modules = "env fs io mem proc rand time"
    functions_of_module["env"] = "args//Vec<Str>/ get/Str/Option<Str>/"
    functions_of_module["fs"] = "read_text/Str/Str/? read_bytes/Str/Vec<u8>/? list_dir/Str/Vec<Str>/? " \
        "write_text/Str+Str//? append_text/Str+Str//? remove/Str//? exists/Str/bool/ is_dir/Str/bool/"
    functions_of_module["io"] = "print/Str// println/Str// eprintln/Str// read_all//Str/"
    functions_of_module["proc"] = "run/Str+Vec<Str>/i64/?"
    functions_of_module["rand"] = "next_u64//u64/"
    functions_of_module["time"] = "now_ms//i64/"
}

function put_imports(    count, position, modules) {
    offer_added_line("E0201 import", "import unknown_module")
    offer_added_line("E0202 import", "import std.fs.UnknownType")
    count = split(standard_modules, modules, " ")
    needed_modules = ""
    has_memory_import = 0
    for (position = 1; position <= count; position++) {
        if (chance(modules[position] == "mem" ? 40 : 10)) {
            put_import(modules[position])
        }
    }
    if (line_count == 0) {
        offer_added_line("E0703 import", "import std.time")
        return
    }
    put_empty_line()
}

function put_import(module) {
    start_line()
    put("import std." module)
    offer_copied_line("E0204 import")
    if (module == "mem") {
        has_memory_import = 1
    } else {
        needed_modules = needed_modules " " module
    }
}

function put_needs(    count, position, modules) {
    count = split(needed_modules, modules, " ")
    if (count == 0) {
        return
    }
    start_line()
    put("@spec(needs: { ")
    for (position = 1; position <= count; position++) {
        put((position == 1 ? "" : ", ") modules[position])
    }
    put(" })")
}

function put_uses_of_modules(    count, position, modules) {
    if (has_memory_import) {
        put_use_of_memory()
    }
    count = split(needed_modules, modules, " ")
    for (position = 1; position <= count; position++) {
        put_use_of_module(modules[position])
    }
}

function put_use_of_memory() {
    start_line()
    put("var slot = 1")
    declare_local("slot", "i64", 1, 0)
    start_line()
    put("assert mem.replace(mut slot, 2) < slot")
    use_local(local_count)
}

function put_use_of_module(module,    parts, name) {
    split(pick_word(functions_of_module[module]), parts, "/")
    start_line()
    if (parts[3] != "") {
        name = new_name(variable_words)
        put("let " name " = ")
    }
    put(module)
    offer_change("E0205 module", piece_count, piece_count, "unknown_name")
    put("." parts[1])
    offer_change("E0208 function of a module", piece_count, piece_count, ".unknown_function")
    put_arguments_of_module(parts[2])
    put(parts[4])
    if (parts[3] != "") {
        declare_local(name, parts[3], 0, 1)
    }
}

function put_arguments_of_module(line,    count, position, types) {
    count = split(line, types, "+")
    put("(")
    for (position = 1; position <= count; position++) {
        put(position == 1 ? "" : ", ")
        put_expected("argument of a module", types[position], 1, 0, 0)
    }
    put(")")
    offer_change("E0216 function of a module", piece_count, piece_count, count == 0 ? "1)" : ", 1)")
}
