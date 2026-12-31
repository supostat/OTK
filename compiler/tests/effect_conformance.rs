mod checked_program;
mod conformance_suite;
mod otk0_command;
mod source_directory;

use checked_program::{assert_check, assert_check_of};
use conformance_suite::assert_suite_passes;

const LINKS_IN_A_CHAIN: usize = 20_000;

#[test]
fn every_wrong_use_of_an_effect_gives_its_one_diagnostic() {
    assert_suite_passes(&["tests/compile-fail/effects"]);
}

#[test]
fn right_uses_of_effects_give_none() {
    assert_suite_passes(&["tests/check-pass/effects"]);
}

#[test]
fn a_function_that_lacks_several_effects_gives_one_diagnostic_at_the_first_place() {
    assert_check(
        "several_missing_effects",
        concat!(
            "import std.env\nimport std.fs\nimport std.io\nimport std.time\n\n",
            "@spec(needs: { env, fs })\n",
            "pub fn is_known(name: Str) -> bool {\n",
            "    return env.get(name).is_some() || fs.exists(name)\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn show(name: Str) -> i64 {\n",
            "    return match name.len() {\n",
            "        0 => {\n            io.print(\"nothing\")\n            1\n        },\n",
            "        _ => if is_known(name) {\n            time.now_ms()\n        } else {\n            0\n        },\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:15:16: error[E0301] effect_not_declared: ",
            "`show` calls `io.print` but `io` is not listed in `needs` of its @spec; ",
            "`needs` also lacks `env`, `time`\n",
            "  fix: on line 11 replace `{ fs }` with `{ env, fs, io, time }`\n",
        ),
    );
}

#[test]
fn a_call_that_needs_several_effects_gives_one_diagnostic() {
    assert_check(
        "call_with_several_missing_effects",
        concat!(
            "import std.env\nimport std.fs\nimport std.io\n\n",
            "@spec(needs: { env, fs, io })\n",
            "pub fn show(name: Str) {\n",
            "    if env.get(name).is_some() || fs.exists(name) {\n        io.print(name)\n    }\n}\n\n",
            "@spec(needs: { fs })\n",
            "test \"a name\" {\n    show(\"a\")\n    show(\"b\")\n}\n",
        ),
        concat!(
            "main.otk:14:5: error[E0301] effect_not_declared: ",
            "this test calls `show` but `env` is not listed in `needs` of its @spec; ",
            "`needs` also lacks `io`\n",
            "  fix: on line 12 replace `{ fs }` with `{ env, fs, io }`\n",
        ),
    );
}

#[test]
fn a_function_is_compared_with_what_its_callee_declares() {
    assert_check(
        "chain_without_needs",
        concat!(
            "import std.io\n\n",
            "pub fn first() {\n    second()\n}\n\n",
            "pub fn second() {\n    third()\n}\n\n",
            "pub fn third() {\n    io.print(\"third\")\n}\n",
        ),
        concat!(
            "main.otk:12:8: error[E0301] effect_not_declared: ",
            "`third` calls `io.print` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 11 insert `@spec(needs: { io })`\n",
        ),
    );
}

#[test]
fn a_missing_effect_does_not_wait_for_other_errors() {
    assert_check(
        "missing_effects_beside_other_errors",
        concat!(
            "import std.fs\n\n",
            "pub fn first(path: Str) -> bool {\n",
            "    let size: Str = 1\n",
            "    return fs.exists(size)\n}\n\n",
            "pub fn second(path: Str) -> Str {\n    return fs.read_text(path)\n}\n\n",
            "pub fn third(path: Str) -> bool {\n    return try fs.exists(path) == true\n}\n\n",
            "pub fn fourth(path: Str) -> bool {\n    return true\n    return fs.exists(path)\n}\n\n",
            "pub fn fifth(path: Str) -> bool {\n    return fs.exists(path, 1)\n}\n",
        ),
        concat!(
            "main.otk:4:21: error[E0209] type_mismatch: expected `Str`, found `i64`\n",
            "main.otk:5:15: error[E0301] effect_not_declared: ",
            "`first` calls `fs.exists` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 3 insert `@spec(needs: { fs })`\n",
            "main.otk:9:15: error[E0301] effect_not_declared: ",
            "`second` calls `fs.read_text` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 8 insert `@spec(needs: { fs })`\n",
            "main.otk:9:15: error[E0402] error_not_handled: ",
            "`fs.read_text` can fail with `FsError`: ",
            "pass the error on with `fs.read_text(...)?` ",
            "or look at it with `match try fs.read_text(...)`\n",
            "main.otk:13:12: error[E0405] not_a_call: ",
            "`try` applies only to a call, and `fs.exists(path) == true` is not one\n",
            "main.otk:13:19: error[E0301] effect_not_declared: ",
            "`third` calls `fs.exists` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 12 insert `@spec(needs: { fs })`\n",
            "main.otk:18:5: error[E0706] unreachable_code: ",
            "this code is never reached: the statement before it never ends\n",
            "main.otk:18:15: error[E0301] effect_not_declared: ",
            "`fourth` calls `fs.exists` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 16 insert `@spec(needs: { fs })`\n",
            "main.otk:22:15: error[E0216] wrong_argument_count: ",
            "`exists` takes 1 argument, not 2\n",
            "main.otk:22:15: error[E0301] effect_not_declared: ",
            "`fifth` calls `fs.exists` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 21 insert `@spec(needs: { fs })`\n",
        ),
    );
}

#[test]
fn a_call_without_its_effect_and_its_error_gives_both_diagnostics() {
    assert_check(
        "missing_effect_and_missing_error_of_a_call",
        concat!(
            "import std.fs\n",
            "import std.fs.FsError\n\n",
            "pub fn first(path: Str) -> Str {\n    return fs.read_text(path)?\n}\n\n",
            "@spec(needs: { fs }, fails: { FsError })\n",
            "pub fn second(path: Str) -> Str {\n    return fs.read_text(path)?\n}\n",
        ),
        concat!(
            "main.otk:5:15: error[E0301] effect_not_declared: ",
            "`first` calls `fs.read_text` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 4 insert `@spec(needs: { fs })`\n",
            "main.otk:5:30: error[E0401] error_not_declared: ",
            "`first` propagates `FsError` from `fs.read_text` ",
            "but `FsError` is not listed in `fails` of its @spec\n",
        ),
    );
}

#[test]
fn an_unknown_effect_may_be_the_missing_one() {
    assert_check(
        "missing_effects_beside_unknown_ones",
        concat!(
            "import std.fs\nimport std.io\n\n",
            "@spec(needs: { file, io, stdio })\n",
            "pub fn first(path: Str) -> bool {\n",
            "    io.print(path)\n    return fs.exists(path)\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn second(path: Str) -> bool {\n    return first(path)\n}\n\n",
            "pub fn third(path: Str) {\n    io.print(path)\n}\n",
        ),
        concat!(
            "main.otk:4:16: error[E0302] unknown_effect: there is no effect `file`; ",
            "the effects are `env`, `fs`, `io`, `net`, `proc`, `rand`, `time`\n",
            "main.otk:4:26: error[E0302] unknown_effect: there is no effect `stdio`; ",
            "the effects are `env`, `fs`, `io`, `net`, `proc`, `rand`, `time`\n",
            "main.otk:12:12: error[E0301] effect_not_declared: ",
            "`second` calls `first` but `io` is not listed in `needs` of its @spec\n",
            "  fix: on line 10 replace `{ fs }` with `{ fs, io }`\n",
            "main.otk:16:8: error[E0301] effect_not_declared: ",
            "`third` calls `io.print` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 15 insert `@spec(needs: { io })`\n",
        ),
    );
}

#[test]
fn an_effect_in_a_condition_says_nothing_about_the_needs_of_the_function() {
    assert_check(
        "effects_of_conditions",
        concat!(
            "import std.fs\nimport std.time\n\n",
            "@spec(needs: { fs, time })\n",
            "pub fn is_fresh(path: Str) -> bool {\n",
            "    return fs.exists(path) && time.now_ms() > 0\n}\n\n",
            "pub type Moment = i64 where self > time.now_ms() && is_fresh(\"a\")\n\n",
            "@spec(\n    requires: { fs.exists(path) },\n",
            "    ensures: { result == old(is_fresh(path)) },\n)\n",
            "pub fn is_long(path: Str) -> bool {\n    return path.len() > 9\n}\n\n",
            "@spec(\n    needs: { fs, time },\n    requires: { is_fresh(path) },\n)\n",
            "pub fn is_short(path: Str) -> bool {\n    return path.len() < 9\n}\n",
        ),
        concat!(
            "main.otk:9:41: error[E0304] effect_in_condition: `time.now_ms` needs `time`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:9:53: error[E0304] effect_in_condition: `is_fresh` needs `fs`, `time`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:12:20: error[E0304] effect_in_condition: `fs.exists` needs `fs`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:13:30: error[E0304] effect_in_condition: `is_fresh` needs `fs`, `time`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:21:17: error[E0304] effect_in_condition: `is_fresh` needs `fs`, `time`, ",
            "and a condition calls only pure functions: move this call into a body\n",
        ),
    );
}

#[test]
fn the_message_about_an_unused_effect_says_who_passes_it_on() {
    assert_check(
        "unused_effects",
        concat!(
            "import std.io\n\n",
            "@spec(needs: { fs, io, time })\n",
            "pub fn alone(text: Str) {\n    io.print(text)\n}\n\n",
            "@spec(needs: { io })\n",
            "pub fn repeated(size: i64) -> i64 {\n",
            "    return if size == 0 { 0 } else { repeated(size - 1) }\n}\n\n",
            "@spec(needs: { io, rand })\n",
            "pub fn first(size: i64) -> i64 {\n    return second(size)\n}\n\n",
            "@spec(needs: { io, rand })\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    if size == 0 {\n        io.print(\"none\")\n    }\n",
            "    return third(size)\n}\n\n",
            "@spec(needs: { io, rand })\n",
            "pub fn third(size: i64) -> i64 {\n    return first(size - 1)\n}\n",
        ),
        concat!(
            "main.otk:3:16: error[E0303] unused_effect: ",
            "`alone` never uses `fs`: remove it from `needs`\n",
            "  fix: on line 3 replace `{ fs, io, time }` with `{ io, time }`\n",
            "main.otk:3:24: error[E0303] unused_effect: ",
            "`alone` never uses `time`: remove it from `needs`\n",
            "main.otk:8:16: error[E0303] unused_effect: ",
            "`repeated` needs `io` only to call itself, and nothing uses it: ",
            "remove it from `needs`\n",
            "  fix: delete line 8 `@spec(needs: { io })`\n",
            "main.otk:13:20: error[E0303] unused_effect: ",
            "`first`, `second`, `third` need `rand` only to call each other, ",
            "and nothing uses it: remove it from `needs` of each\n",
            "  fix: on line 13 replace `{ io, rand }` with `{ io }`\n",
        ),
    );
}

#[test]
fn functions_that_call_each_other_share_their_effects_whatever_their_marks_are() {
    assert_check(
        "groups_of_effects",
        concat!(
            "@spec(\n    needs: { io },\n    fails: { Str },\n)\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    if size == 0 {\n        fail \"none\"\n    }\n",
            "    return second(size - 1)\n}\n\n",
            "@spec(needs: { io })\n",
            "pub fn second(size: i64) -> i64 {\n",
            "    return match try first(size) {\n",
            "        Ok(found) => found,\n",
            "        Err(_: Str) => 0,\n",
            "    }\n}\n",
        ),
        concat!(
            "main.otk:2:14: error[E0303] unused_effect: ",
            "`first`, `second` need `io` only to call each other, ",
            "and nothing uses it: remove it from `needs` of each\n",
            "  fix: delete line 2 `    needs: { io },`\n",
        ),
    );
}

#[test]
fn an_effect_written_twice_is_reported_at_each_further_place_that_is_needed() {
    assert_check(
        "effects_written_twice",
        concat!(
            "import std.io\n\n",
            "@spec(needs: { io, io, net, net, io, time, time })\n",
            "pub fn show(text: Str) {\n    io.print(text)\n}\n",
        ),
        concat!(
            "main.otk:3:20: error[E0303] unused_effect: ",
            "`io` is written twice in `needs`: remove this one\n",
            "  fix: on line 3 replace `{ io, io, net, net, io, time, time }` with `{ io, net, time }`\n",
            "main.otk:3:24: error[E0303] unused_effect: ",
            "no function needs `net` yet: remove it from `needs`\n",
            "main.otk:3:34: error[E0303] unused_effect: ",
            "`io` is written twice in `needs`: remove this one\n",
            "main.otk:3:38: error[E0303] unused_effect: ",
            "`show` never uses `time`: remove it from `needs`\n",
        ),
    );
}

#[test]
fn an_unused_effect_waits_until_the_called_functions_of_all_modules_are_right() {
    assert_check_of(
        "unused_effects_above_a_missing_one",
        &[
            (
                "main.otk",
                concat!(
                    "import middle\nimport shapes\nimport unparsed\n\n",
                    "@spec(needs: { fs })\n",
                    "pub fn first(path: Str) -> bool {\n    return middle.is_absent(path)\n}\n\n",
                    "@spec(needs: { fs })\n",
                    "pub fn second() -> i64 {\n    return unparsed.size()\n}\n\n",
                    "@spec(needs: { fs })\n",
                    "pub fn third() -> i64 {\n    return shapes.double(1)\n}\n",
                ),
            ),
            (
                "middle.otk",
                concat!(
                    "import shapes\n\n",
                    "@spec(needs: { fs })\n",
                    "pub fn is_absent(path: Str) -> bool {\n    return !shapes.is_present(path)\n}\n",
                ),
            ),
            (
                "shapes.otk",
                concat!(
                    "import std.fs\n\n",
                    "pub fn is_present(path: Str) -> bool {\n    return fs.exists(path)\n}\n\n",
                    "pub fn double(size: i64) -> i64 {\n    return size * 2\n}\n",
                ),
            ),
            ("unparsed.otk", "pub fn size( {\n}\n"),
        ],
        concat!(
            "main.otk:15:16: error[E0303] unused_effect: ",
            "`third` never uses `fs`: remove it from `needs`\n",
            "  fix: delete line 15 `@spec(needs: { fs })`\n",
            "shapes.otk:4:15: error[E0301] effect_not_declared: ",
            "`is_present` calls `fs.exists` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 3 insert `@spec(needs: { fs })`\n",
            "unparsed.otk:1:14: error[E0101] unexpected_token: expected a parameter name, found `{`\n",
        ),
    );
}

#[test]
fn unused_names_do_not_wait_for_each_other_and_wait_for_needless_marks() {
    assert_check(
        "unused_effects_beside_others",
        concat!(
            "@spec(\n    needs: { fs },\n    fails: { Str },\n)\n",
            "pub fn first(size: i64) -> i64 {\n    return size\n}\n\n",
            "@spec(\n    needs: { fs, io },\n    fails: { Str },\n)\n",
            "pub fn second(size: i64) -> i64 {\n    return first(size)?\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn third(text: Str) -> i64 {\n    return text.len()?\n}\n",
        ),
        concat!(
            "main.otk:2:14: error[E0303] unused_effect: ",
            "`first` never uses `fs`: remove it from `needs`\n",
            "  fix: delete line 2 `    needs: { fs },`\n",
            "main.otk:3:14: error[E0403] unused_error: ",
            "`first` never fails with `Str`: remove it from `fails`\n",
            "main.otk:10:18: error[E0303] unused_effect: ",
            "`second` never uses `io`: remove it from `needs`\n",
            "  fix: on line 10 replace `{ fs, io }` with `{ fs }`\n",
            "main.otk:19:22: error[E0404] call_cannot_fail: ",
            "`text.len` cannot fail: remove the `?`\n",
            "  fix: on line 19 replace `text.len()?` with `text.len()`\n",
        ),
    );
}

#[test]
fn a_long_chain_of_calls_with_an_effect_is_checked() {
    let mut text = String::from("import std.io\n\n");
    for link in 1..LINKS_IN_A_CHAIN {
        text.push_str(&format!(
            "@spec(needs: {{ io, time }})\npub fn link_{link}() {{\n    link_{}()\n}}\n\n",
            link + 1
        ));
    }
    text.push_str(&format!(
        "@spec(needs: {{ io, time }})\npub fn link_{LINKS_IN_A_CHAIN}() {{\n    io.print(\"end\")\n}}\n"
    ));
    let last_specification = 3 + 5 * (LINKS_IN_A_CHAIN - 1);
    assert_check(
        "long_chain_of_effects",
        &text,
        &format!(
            concat!(
                "main.otk:{}:20: error[E0303] unused_effect: ",
                "`link_{}` never uses `time`: remove it from `needs`\n",
                "  fix: on line {} replace `{{ io, time }}` with `{{ io }}`\n",
            ),
            last_specification, LINKS_IN_A_CHAIN, last_specification
        ),
    );
}

#[test]
fn a_call_with_an_effect_in_a_condition_says_nothing_about_its_errors() {
    assert_check(
        "effects_and_errors_of_conditions",
        concat!(
            "import std.fs\nimport std.fs.FsError\n\n",
            "@spec(\n    needs: { fs },\n    fails: { FsError },\n)\n",
            "pub fn load(path: Str) -> i64 {\n    return fs.read_text(path)?.len()\n}\n\n",
            "@spec(fails: { FsError })\n",
            "pub fn refuse(path: Str) -> bool {\n    fail FsError.Other(path)\n}\n\n",
            "@spec(\n",
            "    requires: {\n",
            "        load(path) > 0,\n",
            "        load(path)? > 0,\n",
            "        refuse(path),\n",
            "        refuse(path)?,\n",
            "    },\n)\n",
            "pub fn first(path: Str) -> i64 {\n    return load(path)\n}\n",
        ),
        concat!(
            "main.otk:19:9: error[E0304] effect_in_condition: `load` needs `fs`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:20:9: error[E0304] effect_in_condition: `load` needs `fs`, ",
            "and a condition calls only pure functions: move this call into a body\n",
            "main.otk:21:9: error[E0402] error_not_handled: `refuse` can fail with `FsError`, ",
            "and a condition cannot: look at the error with `match try refuse(...)`\n",
            "main.otk:22:21: error[E0401] error_not_declared: a condition cannot fail: ",
            "look at the error of `refuse` with `match try refuse(...)`\n",
            "main.otk:26:12: error[E0301] effect_not_declared: ",
            "`first` calls `load` but `fs` is not listed in `needs` of its @spec\n",
            "  fix: before line 18 insert `    needs: { fs },`\n",
            "main.otk:26:12: error[E0402] error_not_handled: `load` can fail with `FsError`: ",
            "pass the error on with `load(...)?` or look at it with `match try load(...)`\n",
        ),
    );
}

#[test]
fn a_function_is_not_asked_for_an_effect_that_its_group_only_passes_around() {
    assert_check(
        "effects_that_groups_pass_around",
        concat!(
            "import std.io\n\n",
            "pub fn first(size: i64) -> i64 {\n    return second(size - 1)\n}\n\n",
            "@spec(needs: { fs, time })\n",
            "pub fn second(size: i64) -> i64 {\n    return third(size - 1)\n}\n\n",
            "@spec(needs: { fs })\n",
            "pub fn third(size: i64) -> i64 {\n",
            "    return if size == 0 { 0 } else { first(size - 1) }\n}\n\n",
            "@spec(needs: { rand })\n",
            "pub fn fourth(size: i64) -> i64 {\n",
            "    return if size == 0 { 0 } else { fifth(fourth(size - 1)) }\n}\n\n",
            "pub fn fifth(size: i64) -> i64 {\n",
            "    return if size == 0 { 0 } else { fourth(size - 1) }\n}\n",
        ),
        concat!(
            "main.otk:7:16: error[E0303] unused_effect: ",
            "`second`, `third` need `fs` only to call each other, ",
            "and nothing uses it: remove it from `needs` of each\n",
            "  fix: on line 7 replace `{ fs, time }` with `{ time }`\n",
            "main.otk:7:20: error[E0303] unused_effect: ",
            "`second` never uses `time`: remove it from `needs`\n",
            "main.otk:17:16: error[E0303] unused_effect: ",
            "`fourth` needs `rand` only to call itself, and nothing uses it: ",
            "remove it from `needs`\n",
            "  fix: delete line 17 `@spec(needs: { rand })`\n",
        ),
    );
}

#[test]
fn a_function_is_asked_for_an_effect_that_its_group_uses_or_that_comes_from_outside() {
    assert_check(
        "effects_that_groups_use",
        concat!(
            "import std.io\n\n",
            "pub fn first(size: i64) -> i64 {\n    return second(size - 1)\n}\n\n",
            "@spec(needs: { fs, io })\n",
            "pub fn second(size: i64) -> i64 {\n    return third(size - 1)\n}\n\n",
            "@spec(needs: { fs, io })\n",
            "pub fn third(size: i64) -> i64 {\n",
            "    io.print(\"third\")\n",
            "    return if size == 0 { 0 } else { first(size - 1) }\n}\n\n",
            "pub fn outside(size: i64) -> i64 {\n    return third(size)\n}\n",
        ),
        concat!(
            "main.otk:4:12: error[E0301] effect_not_declared: ",
            "`first` calls `second` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 3 insert `@spec(needs: { io })`\n",
            "main.otk:19:12: error[E0301] effect_not_declared: ",
            "`outside` calls `third` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 18 insert `@spec(needs: { io })`\n",
        ),
    );
}

#[test]
fn an_unused_effect_is_named_only_at_the_function_that_lists_it() {
    assert_check(
        "unused_effect_beside_a_used_one",
        concat!(
            "import std.io\n\n@spec(needs: { io, time })\n",
            "pub fn show(text: Str) -> bool {\n    io.print(text)\n    return true\n}\n\n",
            "pub fn first() -> bool {\n    return show(\"first\")\n}\n\n",
            "@spec(requires: { show(text) })\n",
            "pub fn second(text: Str) -> i64 {\n    return text.len()\n}\n",
        ),
        concat!(
            "main.otk:3:20: error[E0303] unused_effect: ",
            "`show` never uses `time`: remove it from `needs`\n",
            "  fix: on line 3 replace `{ io, time }` with `{ io }`\n",
            "main.otk:10:12: error[E0301] effect_not_declared: ",
            "`first` calls `show` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 9 insert `@spec(needs: { io })`\n",
            "main.otk:13:19: error[E0304] effect_in_condition: ",
            "`show` needs `io`, and a condition calls only pure functions: move this ",
            "call into a body\n",
        ),
    );
}

#[test]
fn a_function_between_that_lacks_an_effect_does_not_hide_it_from_its_callers() {
    assert_check(
        "effect_used_deeper",
        concat!(
            "import std.io\n\n@spec(needs: { io })\npub fn deepest() {\n",
            "    io.print(\"deepest\")\n}\n\n",
            "pub fn between() {\n    deepest()\n}\n\n",
            "@spec(needs: { io })\n",
            "pub fn above() {\n    between()\n}\n\n",
            "pub fn top() {\n    above()\n}\n",
        ),
        concat!(
            "main.otk:9:5: error[E0301] effect_not_declared: ",
            "`between` calls `deepest` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 8 insert `@spec(needs: { io })`\n",
            "main.otk:18:5: error[E0301] effect_not_declared: ",
            "`top` calls `above` but `io` is not listed in `needs` of its @spec\n",
            "  fix: before line 17 insert `@spec(needs: { io })`\n",
        ),
    );
}

#[test]
fn the_effects_of_a_function_with_a_wrong_type_are_taken_as_listed() {
    assert_check(
        "effects_of_a_wrong_function",
        concat!(
            "@spec(needs: { time })\n",
            "pub fn broken() -> i64 {\n    return \"one\"\n}\n\n",
            "@spec(needs: { time })\n",
            "pub fn middle() -> i64 {\n    return broken()\n}\n\n",
            "pub fn outer() -> i64 {\n    return middle()\n}\n",
        ),
        concat!(
            "main.otk:3:12: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:12:12: error[E0301] effect_not_declared: ",
            "`outer` calls `middle` but `time` is not listed in `needs` of its @spec\n",
            "  fix: before line 11 insert `@spec(needs: { time })`\n",
        ),
    );
}

#[test]
fn the_effects_of_a_group_with_a_wrong_type_are_asked_of_its_callers() {
    assert_check(
        "effects_of_a_wrong_group",
        concat!(
            "@spec(needs: { time })\n",
            "pub fn first(size: i64) -> i64 {\n",
            "    return if size == 0 { \"none\" } else { second(size - 1) }\n}\n\n",
            "pub fn second(size: i64) -> i64 {\n    return first(size)\n}\n\n",
            "pub fn outside(size: i64) -> i64 {\n    return second(first(size))\n}\n",
        ),
        concat!(
            "main.otk:3:27: error[E0209] type_mismatch: expected `i64`, found `Str`\n",
            "main.otk:11:19: error[E0301] effect_not_declared: ",
            "`outside` calls `first` but `time` is not listed in `needs` of its @spec\n",
            "  fix: before line 10 insert `@spec(needs: { time })`\n",
        ),
    );
}

#[test]
fn an_effect_of_a_condition_does_not_reach_the_callers() {
    assert_check(
        "effects_that_stay_in_conditions",
        concat!(
            "import std.fs\nimport std.time\n\n@spec(\n    needs: { fs },\n",
            "    requires: { fs.exists(path) },\n",
            ")\n",
            "pub fn size_of(path: Str) -> i64 {\n    return path.len()\n}\n\n",
            "@spec(needs: { time }, requires: { is_late(size) })\n",
            "pub fn wait(size: i64) -> i64 {\n    return size\n}\n\n",
            "@spec(needs: { time })\n",
            "fn is_late(size: i64) -> bool {\n    return time.now_ms() > size\n}\n\n",
            "pub fn total(path: Str) -> i64 {\n    return wait(size_of(path))\n}\n",
        ),
        concat!(
            "main.otk:6:20: error[E0304] effect_in_condition: ",
            "`fs.exists` needs `fs`, and a condition calls only pure functions: move ",
            "this call into a body\n",
            "main.otk:12:36: error[E0304] effect_in_condition: ",
            "`is_late` needs `time`, and a condition calls only pure functions: move ",
            "this call into a body\n",
        ),
    );
}
