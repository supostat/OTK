---
name: check-compiler-pass
description: Checks a change of the otk0 compiler before it is called finished, by one mutation for each new rule, a limit in every repair loop, 20 seeds that no earlier check has used, and the list of errors that the generator does not plant. Use it before a commit, or before a phase of a plan is submitted, when the change touches a pass in compiler/src, a test in compiler/tests or a program generator in tests/harness. Not for a change of documents, of examples or of cases alone.
---

# Check a compiler pass

Green tests show that the compiler answers as the tests expect. This check shows two more things: that the tests notice
a wrong answer, and that the compiler answers rightly on programs that nobody has seen.

Work from the root of the repository, in the order of the steps, one command at a time. A test that runs beside a
mutation sees the mutated compiler.

## 1. Start green

A check that was red before a mutation proves nothing.

```sh
cargo test --manifest-path compiler/Cargo.toml
sh tests/conformance.sh compiler/target/debug/otk0 tests/compile-fail tests/check-pass tests/fmt tests/golden
```

Both have to exit with 0.

## 2. One mutation for each new rule

List the rules that the change adds or alters: every condition, every branch and every kind of value that gets an answer
of its own. In a test the rule is what the new assertion demands, in a generator it is what the new branch writes.

For each rule write one file, `build/mutations/<rule>.mutation`. Git ignores the directory, `mkdir -p build/mutations`
makes it.

```
compiler/src/effects/mark_check.rs
test unused_names_and_marks_leave_a_program_by_rounds_of_fixes_and_formatting ... FAILED
--- old
                diagnostic.fix = fix_of_needless_propagation(parsed, call, mark);
--- new
                diagnostic.fix = None;
--- end
```

- Line 1 is the path of the source file from the root of the repository.
- Line 2 is the text that the check prints when it fails. Name the test that is meant to hold the rule.
- The old text occurs exactly once in the source file. It may have several lines, so a neighbouring line makes it
  unique.
- The new text breaks this one rule, and the code still compiles.

Run one mutation at a time, with the test file that is meant to hold the rule. The second column of the table in step 4
names the candidates.

```sh
sh tests/harness/one-mutation.sh build/mutations/<rule>.mutation cargo test --manifest-path compiler/Cargo.toml --test <test file>
```

The last line is the verdict. The whole output stays in `build/mutations/last_output.txt` until the next run.

| Exit code | Verdict | What to do |
|---|---|---|
| 0 | `caught` | The test holds the rule. Go on to the next one. |
| 1 | `not caught`, the command exited with 0 | This test file does not hold the rule. See below. |
| 1 | `not caught`, without the text | The mutated code does not compile, or another test failed. Read the output and correct the mutation or its line 2. |
| 2 | no verdict | Do what the message says. Do not go on while a mutation is in place. |

When a test file does not hold the rule, put `... FAILED` in line 2, which every failing test prints, and run the
mutation with the whole `cargo test --manifest-path compiler/Cargo.toml --no-fail-fast`. If a test fails there, it holds
the rule: name it. If none does, write a case by hand, see it pass, and run the mutation again. If no program can show
the difference, the rule is not needed: take it out of the code, or name it in the report with the reason.

The tool takes the mutation back by itself. After a run that was killed, call
`sh tests/harness/one-mutation.sh restore`. Never use `git restore` for this: the file may hold work that is not
committed.

After the last mutation the mutated compiler still lies in `compiler/target/debug/otk0`, and the scripts take it from
there. So build it again:

```sh
sh tests/harness/one-mutation.sh restore
cargo build --manifest-path compiler/Cargo.toml
```

The first command has to answer `no mutation is in place`.

## 3. A limit in every repair loop

A loop that applies fixes and checks again may never end. Look at the loops before new seeds run through them:

```sh
grep -rn 'with_fixes_applied(\|fixes_by_file(' compiler/tests
```

When the call stands in a helper, look at the loops of the tests that call the helper. Every such loop either has a
fixed number of rounds, or holds its limit inside, before the next repair. The message of the limit has the seed, the
round and the report:

```rust
assert!(rounds < MOST_ROUNDS, "seed {seed}, round {rounds}: {report}");
```

A new limit is a new rule, so it gets its mutation: in `compiler/tests/applied_fixes/mod.rs` the fixes change nothing,
with `String::from(text)` in the place of the joined lines, and the expected text is the start of the message at the
limit, `seed 1, run 5` for a limit of 5 runs. Where another assertion ends the loop earlier, as `a text came back` does,
lower the limit itself to 1 and expect `seed 1, round 1: {`.

## 4. Twenty seeds that no earlier check has used

Take the range that the task names. If it names none, the clock gives one:

```sh
first=$(($(date +%s) - 1700000000)); echo "$first-$((first + 19))"
```

Run every test file that the third column names for the change, with this range and 400 programs for each seed:

```sh
env OTK0_SEEDS=<range> OTK0_PROGRAMS=400 cargo test --manifest-path compiler/Cargo.toml --test <test file>
```

One run took 2 to 5 minutes when this was written. Start it in the background, and the next one after it has ended.

| The change is in | Test files with its cases | Test files on generated programs |
|---|---|---|
| the lexer, the parser | `lexer_conformance`, `lexer_diagnostics`, `lexer_tiling`, `parser_conformance`, `parser_diagnostics`, `parser_truncation`, `syntax_tree_spans` | `random_programs`, `checker_robustness`, `typed_programs` |
| the formatter | `formatter_conformance`, `wire_front_end` | `random_programs`, `generated_set_repairs` |
| modules | `module_conformance`, `module_root` | `checker_robustness`, and `typed_programs` for imports of `std` |
| names, types | `name_conformance`, `type_conformance`, `wire_names_and_types` | `typed_programs`, `checker_robustness` |
| effects, errors | `effect_conformance`, `error_conformance`, `wire_effects_and_errors` | `typed_programs`, `generated_set_repairs`, `checker_robustness` |
| fixes | `removal_fixes`, `single_occurrence_fixes`, `argument_name_fixes`, `specification_fixes` | `typed_programs`, `generated_set_repairs` |
| `tests/harness/random-programs/` | `random_programs` | `random_programs`, `checker_robustness`, for `choices.awk` all four |
| `tests/harness/typed-programs/` | `typed_programs` | `typed_programs`, `generated_set_repairs` |
| a test in `compiler/tests/` | the test itself | the test itself, when it calls `seeds_of_this_run` |
| a shared module in `compiler/tests/` | the tests that `grep -l '^mod <module>;' compiler/tests/*.rs` prints | those of them that call `seeds_of_this_run` |
| anything else in `compiler/src/` or in the scripts of the generators | the whole `cargo test` | all four |

`generated_set_repairs` repairs sets in both directions: sets that say too little, and sets that say too much.

In the output of a failed test there is a line `seed <n>: 400 programs in <directory>` for every seed that it has begun.
The last one is the seed that failed, and `OTK0_SEEDS=<n>-<n>` with the same `OTK0_PROGRAMS=400` repeats it. Only a
count over the whole run, as in `planted_errors_are_varied`, belongs to no single seed: there the programs have lost a
construct, or the compiler no longer gives a fix or a layout of some form. The message names what is missing.

What to do with a program that fails:

1. Cut the program down by hand to the smallest one that still fails.
2. Decide by the description of the language, `docs/otk-spec.md`, whether the compiler or the generator is wrong. Git
   ignores this file. When it is not there or does not decide the question, ask the owner before the commit.
3. Correct it, and pin it by a case written by hand in the directory of its area: in `tests/compile-fail/` with one
   `// expect-error: <code>` at the wrong line, in `tests/check-pass/` without a marker, in `tests/fmt/` as a pair
   `<name>.in.otk` and `<name>.out.otk`.
4. A correction is a change too: do step 2 for its rules, then run the whole range again.

## 5. The list of skipped places

`tests/harness/typed-programs/skipped-places.md` names the places where the generator plants no error, with the answer
of `otk0 check` and what pins it. Its first lines say what an entry is. Bring it up to date:

- **A new branch that writes program text**, in `tests/harness/typed-programs/` or in the functions of
  `compiler/tests/generated_set_repairs.rs` that change sets. Look at every one, also when it has no `offer_` call. When
  a neighbouring branch offers an error for the same construct and this one does not, the condition gets an entry. When
  no branch offers it, the construct gets a line in the second part.
- **A condition that has changed or is gone.** Find its entry with
  `grep -n -F -e '<old condition>' tests/harness/typed-programs/skipped-places.md`, and correct or remove it.
- **An answer of the compiler that has changed, or a new error code.** Find the entries with `grep -n '<code>'` in the
  same file. For each one write the program by hand, run `compiler/target/debug/otk0 check <file>`, and correct the
  answer.

The answer comes from a program that was run, never from reading the code. No diagnostic is pinned by a case in
`tests/check-pass/`, one by a case in `tests/compile-fail/`, several by a test with `assert_check` in `compiler/tests/`.
When one cause gives several diagnostics, write `a question for the owner`, and ask it before the commit.

## 6. End green

After the last edit all commands of the workflow have to exit with 0:

```sh
cargo test --manifest-path compiler/Cargo.toml
cargo clippy --manifest-path compiler/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path compiler/Cargo.toml --check
sh tests/harness/self-test.sh
sh tests/conformance.sh compiler/target/debug/otk0 tests/compile-fail tests/check-pass tests/fmt tests/golden
sh tests/fmt-fixed-point.sh compiler/target/debug/otk0 tests/fmt tests/golden examples
```

The cases G3 and T3 of the self-test hold checksums of generated programs. They turn red when a generator writes other
programs. Put the new sums there only after the seeds of step 4 have passed.

## 7. The report

Give the report in the answer that ends the work, in the language of the user. Every line is there, also when it says
that there was nothing.

```
Change: <what it does, in one line>
Green before the mutations: <the commands of step 1>
Green after the last edit: <the commands of step 6>

| Rule | Mutation | Caught by |
|---|---|---|
| <rule> | <file>: <old text> → <new text> | <test> |

Cases added for rules that no test held: <paths, or none>
Repair loops: <loop: its limit and the message at the limit, or no loop has changed>
Seeds: <range>, 400 programs each. <test file>: <passed or failed>, ...
Defects found: <seed, what was wrong, the case that pins it, or none>
Skipped places: <entries added, corrected and removed, or no change>
Questions for the owner: <questions, or none>
Not checked: <what and why, or nothing>
```

A mutation that was not caught, a red seed or a step that was left out stays in the report as it is.
