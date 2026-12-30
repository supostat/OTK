function prepare_standard_functions() {
    standard_modules = "env fs io mem proc rand time"
    functions_of_module["env"] = "args//Vec<Str>/ get/Str/Option<Str>/"
    functions_of_module["fs"] = "read_text/Str/Str/? read_bytes/Str/Vec<u8>/? list_dir/Str/Vec<Str>/? " \
        "write_text/Str+Str//? append_text/Str+Str//? remove/Str//? exists/Str/bool/ is_dir/Str/bool/"
    functions_of_module["io"] = "print/Str// println/Str// eprintln/Str// read_all//Str/"
    functions_of_module["proc"] = "run/Str+Vec<Str>/i64/?"
    functions_of_module["rand"] = "next_u64//u64/"
    functions_of_module["time"] = "now_ms//i64/"
    error_of_module["fs"] = "FsError"
    error_of_module["proc"] = "ProcError"
    variants_of_error["FsError"] = "NotFound Denied Other"
    variants_of_error["ProcError"] = "NotFound Other"
    call_that_can_fail["fs"] = "fs.read_text(\"text\")"
    call_that_can_fail["proc"] = "proc.run(\"text\", [])"
    condition_with_effect["env"] = "env.args().len() > 0"
    condition_with_effect["fs"] = "fs.exists(\"text\")"
    condition_with_effect["io"] = "io.read_all() != \"text\""
    condition_with_effect["proc"] = "(try " call_that_can_fail["proc"] ").is_ok()"
    condition_with_effect["rand"] = "rand.next_u64() > 0"
    condition_with_effect["time"] = "time.now_ms() > 0"
}

function declare_imports(    count, position, modules) {
    imported_modules = ""
    imported_errors = ""
    has_memory_import = 0
    split("", mentions_of_error)
    count = split(standard_modules, modules, " ")
    for (position = 1; position <= count; position++) {
        if (modules[position] == "mem") {
            has_memory_import = chance(40)
        } else if (chance(30)) {
            imported_modules = imported_modules " " modules[position]
            if (modules[position] in error_of_module && chance(70)) {
                declare_error_of_library(error_of_module[modules[position]])
            }
        }
    }
}

function declare_error_of_library(name,    count, position, variants) {
    imported_errors = imported_errors " " name
    form_of[name] = "enum"
    has_copyable_parts[name] = 0
    has_key_parts[name] = 1
    count = split(variants_of_error[name], variants, " ")
    variant_count[name] = count
    for (position = 1; position <= count; position++) {
        variant_name[name, position] = variants[position]
        payload_count[name, position] = 1
        payload_type[name, position, 1] = "Str"
    }
}

function is_error_of_library(name) {
    return name in variants_of_error
}

function mention_error(name) {
    if (is_error_of_library(name)) {
        mentions_of_error[name]++
    }
}

function declare_functions_of_library(    count, position, modules) {
    callable_count = function_count
    count = split(imported_modules, modules, " ")
    for (position = 1; position <= count; position++) {
        declare_functions_of_module(modules[position])
    }
}

function declare_functions_of_module(module,    count, position, functions, parts) {
    count = split(functions_of_module[module], functions, " ")
    for (position = 1; position <= count; position++) {
        split(functions[position], parts, "/")
        callable_count++
        module_of_function[callable_count] = module
        function_name[callable_count] = parts[1]
        declare_parameters_of_library(callable_count, parts[2])
        function_result[callable_count] = parts[3]
        function_needs[callable_count] = module
        function_errors[callable_count] = parts[4] == "?" ? error_of_module[module] : ""
        is_written[callable_count] = 1
    }
}

function declare_parameters_of_library(called, line,    position, types) {
    first_parameter[called] = 1
    parameter_count[called] = split(line, types, "+")
    for (position = 1; position <= parameter_count[called]; position++) {
        parameter_name[called, position] = "_"
        parameter_type[called, position] = types[position]
        parameter_mode[called, position] = ""
    }
}

function put_imports(    count, position, modules) {
    offer_added_line("E0201 import", "import unknown_module")
    offer_added_line("E0202 import", "import std.fs.UnknownType")
    count = split(standard_modules, modules, " ")
    for (position = 1; position <= count; position++) {
        put_import_of_module(modules[position])
    }
    for (position = 1; position <= count; position++) {
        offer_unused_imports(modules[position])
    }
    if (line_count > 0) {
        put_empty_line()
    }
}

function offer_unused_imports(module) {
    if (module != "mem" && !has_word(imported_modules, module)) {
        offer_added_line("E0703 import", "import std." module)
    }
    if (module in error_of_module && !has_word(imported_errors, error_of_module[module])) {
        offer_added_line("E0703 import of a type", "import std." module "." error_of_module[module])
    }
}

function put_import_of_module(module) {
    if (module == "mem" ? !has_memory_import : !has_word(imported_modules, module)) {
        return
    }
    put_import("std." module)
    if (module in error_of_module && has_word(imported_errors, error_of_module[module])) {
        put_import("std." module "." error_of_module[module])
    }
}

function put_import(path) {
    start_line()
    put("import " path)
    offer_copied_line("E0204 import")
}

function put_use_of_memory() {
    start_line()
    put("var slot = 1")
    declare_local("slot", "i64", 1, 0)
    start_line()
    put("assert mem.replace(mut slot, 2) < slot")
    use_local(local_count)
}

function put_function_of_library(called) {
    put(module_of_function[called])
    offer_change("E0205 module", piece_count, piece_count, "unknown_name")
    put("." function_name[called])
    offer_change("E0208 function of a module", piece_count, piece_count, ".unknown_function")
}

function put_uses_of_errors(    count, position, errors) {
    count = split(imported_errors, errors, " ")
    for (position = 1; position <= count; position++) {
        if (!(errors[position] in mentions_of_error)) {
            start_line()
            put("debug(")
            put_variant(errors[position], 1)
            put(")")
        }
    }
}
