#!/bin/sh
set -u
LC_ALL=C
export LC_ALL

harness=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P) || exit 2
fake_compilers=$harness/fake-compilers

work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

for repository in valid undeclared; do
    cp -R "$harness/fixtures/$repository" "$work/$repository"
    mkdir "$work/$repository/tests/harness"
    cp "$harness/../conformance.sh" "$work/$repository/tests/conformance.sh"
    cp "$harness/compiler-checks.sh" "$work/$repository/tests/harness/compiler-checks.sh"
done
mkdir "$work/valid/tests/run-pass/empty" "$work/valid/tests/other"
cp "$work/valid/tests/run-pass/hello.otk" "$work/valid/tests/other/hello.otk"

failed=0

expect() {
    if [ "$2" = "$3" ]; then
        printf 'ok %s\n' "$1"
    else
        failed=$((failed + 1))
        printf 'FAIL %s\n--- expected\n%s\n--- actual\n%s\n---\n' "$1" "$2" "$3"
    fi
}

expect_script() {
    script=$1
    name=$2
    expected=$3
    repository=$4
    shift 4
    output=$(cd "$work/$repository" && sh "tests/$script" "$@" 2>&1)
    status=$?
    expect "$name" "$expected" "$(printf '%s\n' "$output" | sed '/^usage:/,$d')
exit $status"
}

expect_runner() {
    expect_script conformance.sh "$@"
}

expect_one_failure() {
    expect_runner "$1" "FAIL $4: $5
0 passed, 1 failed
exit 1" "$2" "$fake_compilers/$3" "$4"
}

checksums() {
    (cd "$1" && find . -type f -exec cksum {} + | sort)
}

untouched_suite=$(checksums "$work/valid")

all_suites='tests/run-pass/hello.otk tests/run-pass/three_lines.otk tests/compile-fail tests/check-pass tests/panic tests/fmt tests/unit tests/golden'

expect_runner 'R1 one wrong case among right ones is named and the run is red' \
    'FAIL tests/run-pass/three_lines.otk: standard output differs at line 3
1 passed, 1 failed
exit 1' \
    valid "$fake_compilers/one-wrong-program.sh" tests/run-pass/hello.otk tests/run-pass/three_lines.otk

expect_one_failure 'R2 a directory without cases is red' \
    valid correct.sh tests/run-pass/empty 'holds no cases'
expect_runner 'R2 a directory without cases is red beside a green one' \
    'FAIL tests/run-pass/empty: holds no cases
1 passed, 1 failed
exit 1' \
    valid "$fake_compilers/correct.sh" tests/unit tests/run-pass/empty

expect_one_failure 'R3 run-pass without a marker fails' \
    undeclared correct.sh tests/run-pass/no_marker.otk 'has no // expect-stdout: marker'
expect_one_failure 'R3 compile-fail without a marker fails' \
    undeclared correct.sh tests/compile-fail/no_marker.otk 'needs exactly one // expect-error: marker, has 0'
expect_one_failure 'R3 compile-fail with two markers fails' \
    undeclared correct.sh tests/compile-fail/two_markers.otk 'needs exactly one // expect-error: marker, has 2'
expect_one_failure 'R3 panic without a marker fails' \
    undeclared correct.sh tests/panic/no_marker.otk 'needs exactly one // expect-panic: marker, has 0'
expect_one_failure 'R3 name.in.otk without name.out.otk fails' \
    undeclared correct.sh tests/fmt/no_output.in.otk 'is not a pair of name.in.otk and name.out.otk'
expect_runner 'R3 name.out.otk without name.in.otk fails' \
    'FAIL tests/fmt/no_input.in.otk: is not a pair of name.in.otk and name.out.otk
FAIL tests/fmt/no_output.in.otk: is not a pair of name.in.otk and name.out.otk
0 passed, 2 failed
exit 1' \
    undeclared "$fake_compilers/correct.sh" tests/fmt
expect_one_failure 'R3 unit without a test block fails' \
    undeclared correct.sh tests/unit/no_test.otk 'has no test block'
expect_runner 'R3 a golden source without a dump fails' \
    'FAIL tests/golden/lex/no_dump.tokens: the dump is missing
0 passed, 1 failed
exit 1' \
    undeclared "$fake_compilers/correct.sh" tests/golden/lex
expect_one_failure 'R3 a golden dump without a source fails' \
    undeclared correct.sh tests/golden/examples/no_source.tokens 'has no source file'

expect_one_failure 'R4 a failed build fails the case' \
    valid build-fails.sh tests/run-pass/hello.otk 'build exited with 1'
expect_one_failure 'R4 exit 1 with the right output fails' \
    valid program-with-exit-1.sh tests/run-pass/hello.otk 'the program exited with 1 instead of 0'
expect_one_failure 'R4 one extra line of output fails' \
    valid program-with-extra-line.sh tests/run-pass/hello.otk 'standard output differs at line 1'

expect_one_failure 'R5 another code on the marked line fails' \
    valid diagnostic-with-other-code.sh tests/compile-fail/unexpected_token.otk \
    'expected E0101 at line 2, got E0199 at line 2'
expect_one_failure 'R5 the marked code on another line fails' \
    valid diagnostic-on-other-line.sh tests/compile-fail/unexpected_token.otk \
    'expected E0101 at line 2, got E0101 at line 1'
expect_one_failure 'R5 a second diagnostic fails' \
    valid diagnostic-with-second-one.sh tests/compile-fail/unexpected_token.otk \
    'check reported 2 diagnostics instead of 1'
expect_one_failure 'R5 the right diagnostic with exit 0 fails' \
    valid diagnostic-with-exit-0.sh tests/compile-fail/unexpected_token.otk \
    'check exited with 0 instead of 1'

expect_runner 'R6 the line inside fix is not the line of the diagnostic' \
    '1 passed, 0 failed
exit 0' \
    valid "$fake_compilers/correct.sh" tests/compile-fail/undeclared_effect.otk

expect_one_failure 'R7 the panic text with exit 1 fails' \
    valid panic-with-exit-1.sh tests/panic/division.otk 'the program exited with 1 instead of 101'
expect_one_failure 'R7 exit 101 without the panic text fails' \
    valid panic-without-text.sh tests/panic/division.otk \
    'standard error does not contain: division by zero'

expect_one_failure 'R8 a wrong formatter output fails' \
    valid formatter-without-effect.sh tests/fmt/spacing.in.otk 'formatted text differs at line 1'
expect_one_failure 'R8 a formatter without a fixed point fails' \
    valid formatter-without-fixed-point.sh tests/fmt/spacing.in.otk \
    'name.out.otk is not a fixed point, it changes at line 3'

expect_one_failure 'R9 failing tests fail the case' \
    valid failing-tests.sh tests/unit/sum.otk 'test exited with 1'

expect_one_failure 'R10 a token dump without its last newline fails' \
    valid dump-without-last-newline.sh tests/golden/lex/constant.tokens 'lex output differs at line 9'
expect_one_failure 'R10 a tree dump without its last newline fails' \
    valid dump-without-last-newline.sh tests/golden/parse/constant.tree 'parse output differs at line 1'

expect_runner 'R11 an unknown suite directory is a usage error' \
    'conformance: not inside a suite directory: tests/other
exit 2' \
    valid "$fake_compilers/correct.sh" tests/other
expect_runner 'R11 a missing compiler is a usage error' \
    'conformance: no executable compiler at build/absent
exit 2' \
    valid build/absent tests/unit
expect_runner 'R11 a missing path is a usage error' \
    'conformance: no such path: tests/unit/absent.otk
exit 2' \
    valid "$fake_compilers/correct.sh" tests/unit/absent.otk

expect_one_failure 'R14 check-pass with a diagnostic and exit 0 fails' \
    valid check-with-output.sh tests/check-pass/constant.otk 'check printed something'
expect_one_failure 'R14 check-pass with a message on standard error fails' \
    valid check-with-error-output.sh tests/check-pass/constant.otk 'check printed something'
expect_one_failure 'R14 check-pass with a silent exit 1 fails' \
    valid check-with-exit-1.sh tests/check-pass/constant.otk 'check exited with 1'

for path in check-pass/two_modules check-pass/two_modules/main.otk check-pass/two_modules/nested/main.otk \
    check-pass/two_modules/nested compile-fail/two_modules compile-fail/two_modules/lexer.otk; do
    expect_runner "R15 $path is one case" \
        '1 passed, 0 failed
exit 0' \
        valid "$fake_compilers/correct.sh" "tests/$path"
done

expect_one_failure 'R16 modules without a marker fail' \
    undeclared correct.sh tests/compile-fail/tree_without_marker \
    'needs exactly one // expect-error: marker, has 0'
expect_one_failure 'R16 modules with a marker in each of two files fail' \
    undeclared correct.sh tests/compile-fail/tree_with_two_markers \
    'needs exactly one // expect-error: marker, has 2'

expect_one_failure 'R17 the right diagnostic in another file of the case fails' \
    valid diagnostic-in-other-file.sh tests/compile-fail/two_modules \
    'the diagnostic names tests/compile-fail/two_modules/main.otk instead of tests/compile-fail/two_modules/lexer.otk'

expect_one_failure 'R18 check-pass with a marker fails' \
    undeclared correct.sh tests/check-pass/marked.otk 'holds a // expect- marker'
expect_one_failure 'R18 check-pass with a marker in an imported module fails' \
    undeclared correct.sh tests/check-pass/marked_module 'holds a // expect- marker'

# shellcheck disable=SC2086
expect_runner 'R13 a correct compiler passes every case' \
    '14 passed, 0 failed
exit 0' \
    valid "$fake_compilers/correct.sh" $all_suites
expect 'R12 the suite is unchanged by a formatter that rewrites its input' \
    "$untouched_suite" "$(checksums "$work/valid")"

programs=$work/programs
mkdir -p "$programs/tests/harness" "$programs/tests/fmt" "$programs/right" "$programs/broken" \
    "$programs/mixed" "$programs/unsorted" "$programs/empty" "$programs/commented" \
    "$programs/quoted" "$programs/blanks"
cp "$harness/../fmt-fixed-point.sh" "$programs/tests/fmt-fixed-point.sh"
cp "$harness/compiler-checks.sh" "$programs/tests/harness/compiler-checks.sh"
printf '// a program\nopen  file\nclose  file\n' > "$programs/right/spaced.otk"
printf 'broken program\n' > "$programs/broken/broken.otk"
cp "$programs/right/spaced.otk" "$programs/broken/broken.otk" "$programs/mixed"
printf 'import b\nimport a\n' > "$programs/unsorted/imports.otk"
cp "$programs/unsorted/imports.otk" "$programs/tests/fmt/imports.otk"
printf '// second\n// first\nopen file\n' > "$programs/commented/two_comments.otk"
cat > "$programs/quoted/slashes_in_string.otk" <<'EOF'
open "a // b"  file
open '"' "a // b"  file
open "\"" "a // b"  file
open '\'' '"' "a // b"  file
EOF
cat > "$programs/quoted/comment_after_quote.otk" <<'EOF'
open '"' // a quote
EOF
cat > "$programs/quoted/comment_after_backslash.otk" <<'EOF'
open "\\" '\\' // a backslash
EOF
printf 'open file\n// a comment  \n// another \t\r\n' > "$programs/blanks/after_comments.otk"
mkdir "$programs/tests/fmt/commented"
cp "$programs/commented/two_comments.otk" "$programs/tests/fmt/commented/two_comments.otk"
untouched_programs=$(checksums "$programs")

expect_fixed_point() {
    expect_script fmt-fixed-point.sh "$1" "$2" programs "$fake_compilers/$3" "$4"
}

expect_fixed_point 'P1 a formatter that changes its own output fails' \
    'FAIL right/spaced.otk: a second fmt changes the file at line 4
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-that-appends-a-line.sh right
expect_fixed_point 'P1 a formatter that fails when it changes a file fails' \
    'FAIL right/spaced.otk: fmt exited with 1
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-that-fails-on-a-change.sh right

expect_fixed_point 'P2 a formatter that drops a statement fails' \
    'FAIL right/spaced.otk: fmt changes the tree at line 2
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-that-drops-a-statement.sh right
expect_fixed_point 'P2 sorted names change the tree outside tests/fmt' \
    'FAIL unsorted/imports.otk: fmt changes the tree at line 1
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-with-fixed-point.sh unsorted
expect_fixed_point 'P2 sorted names are allowed in tests/fmt' \
    '1 passed, 0 failed, 0 skipped
exit 0' \
    formatter-with-fixed-point.sh tests/fmt/imports.otk

expect_fixed_point 'P3 a run over broken files only is red' \
    '0 passed, 0 failed, 1 skipped
exit 1' \
    formatter-with-fixed-point.sh broken
expect_fixed_point 'P3 a broken file beside a right one is skipped' \
    '1 passed, 0 failed, 1 skipped
exit 0' \
    formatter-with-fixed-point.sh mixed
expect_fixed_point 'P3 a run without files is red' \
    '0 passed, 0 failed, 0 skipped
exit 1' \
    formatter-with-fixed-point.sh empty
expect_fixed_point 'P3 a parser that crashes is not taken for a broken file' \
    'FAIL right/spaced.otk: parse exited with 101
0 passed, 1 failed, 0 skipped
exit 1' \
    parser-that-crashes.sh right

expect_fixed_point 'P5 a formatter that drops a comment fails' \
    'FAIL commented/two_comments.otk: fmt changes the list of comments at line 1
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-that-drops-comment-lines.sh commented
expect_fixed_point 'P5 a formatter that swaps two comments fails' \
    'FAIL commented/two_comments.otk: fmt changes the list of comments at line 1
0 passed, 1 failed, 0 skipped
exit 1' \
    formatter-that-swaps-comments.sh commented
expect_fixed_point 'P6 slashes in a string are no comment' \
    '1 passed, 0 failed, 0 skipped
exit 0' \
    formatter-with-fixed-point.sh quoted/slashes_in_string.otk
expect_fixed_point 'P6 a quote or a backslash in a literal does not hide the comment after it' \
    'FAIL quoted/comment_after_backslash.otk: fmt changes the list of comments at line 1
FAIL quoted/comment_after_quote.otk: fmt changes the list of comments at line 1
1 passed, 2 failed, 0 skipped
exit 1' \
    formatter-that-drops-comments-after-code.sh quoted
expect_fixed_point 'P7 blanks at the end of a comment do not count' \
    '1 passed, 0 failed, 0 skipped
exit 0' \
    formatter-with-fixed-point.sh blanks
expect_fixed_point 'P8 comments may move with sorted names in tests/fmt' \
    '1 passed, 0 failed, 0 skipped
exit 0' \
    formatter-that-swaps-comments.sh tests/fmt/commented

expect_fixed_point 'a missing path of the fixed-point script is a usage error' \
    'fmt-fixed-point: no such path: absent
exit 2' \
    formatter-with-fixed-point.sh absent
expect_script fmt-fixed-point.sh 'a missing compiler of the fixed-point script is a usage error' \
    'fmt-fixed-point: no executable compiler at build/absent
exit 2' \
    programs build/absent right

expect 'P4 the sources are unchanged by formatters that rewrite their input' \
    "$untouched_programs" "$(checksums "$programs")"

prepare_generator_directories() {
    mkdir -p "$work/$1/first" "$work/$1/again" "$work/$1/other-seed" "$work/$1/occupied"
    printf 'a file of the user\n' > "$work/$1/occupied/notes.txt"
}

generate() {
    generator=$1
    shift
    (cd "$work/$generator" && sh "$harness/../$generator.sh" "$@" 2>&1)
}

expect_generator_error() {
    name=$1
    expected_error=$2
    shift 2
    output=$(generate "$@")
    status=$?
    expect "$name" "$1: $expected_error
exit 2" "$(printf '%s\n' "$output" | sed '/^usage:/,$d')
exit $status"
}

expect_strict_arguments() {
    untouched_directory=$(checksums "$work/$1/occupied")
    expect_generator_error "$2 a missing directory is a usage error" \
        'no such directory: absent' "$1" absent 3 7
    expect_generator_error "$2 a directory with a file is a usage error" \
        'the directory is not empty: occupied' "$1" occupied 3 7
    expect "$2 a directory with a file stays unchanged" \
        "$untouched_directory" "$(checksums "$work/$1/occupied")"

    expect_generator_error "$3 a run without arguments is a usage error" \
        'a directory, a number of files and a seed are required' "$1"
    for number in 0 -1 1.5 seven 1000000000 ''; do
        expect_generator_error "$3 '$number' files are a usage error" \
            "the number of files is no whole number from 1 to 999999999: $number" \
            "$1" absent "$number" 7
        expect_generator_error "$3 the seed '$number' is a usage error" \
            "the seed is no whole number from 1 to 999999999: $number" \
            "$1" absent 3 "$number"
    done
}

random_programs=$work/random-programs
prepare_generator_directories random-programs
generate random-programs first 3 7
generate random-programs again 3 7
generate random-programs other-seed 3 8

expect 'G1 the same arguments give the same bytes' \
    "$(checksums "$random_programs/first")" "$(checksums "$random_programs/again")"
expect 'G2 another seed gives other bytes in every file' \
    '' "$({ checksums "$random_programs/first"; checksums "$random_programs/other-seed"; } | sort | uniq -d)"
expect 'G3 the bytes do not depend on the awk of the machine' \
    '2232094007 23625' "$(cat "$random_programs"/first/*.otk | cksum)"
expect_strict_arguments random-programs G4 G5
expect 'G6 exactly the asked number of programs is written' \
    'program_1.otk
program_2.otk
program_3.otk' "$(ls -A "$random_programs/first")"

typed_programs=$work/typed-programs
prepare_generator_directories typed-programs
mkdir "$typed_programs/many"
generate typed-programs first 3 7
generate typed-programs again 3 7
generate typed-programs other-seed 3 8
generate typed-programs many 120 7

count_changed_lines() {
    awk '
        NR == FNR { right[++right_count] = $0; next }
        { wrong[++wrong_count] = $0 }
        END {
            shorter_count = right_count < wrong_count ? right_count : wrong_count
            same = 0
            while (same < shorter_count && right[same + 1] == wrong[same + 1]) {
                same++
            }
            while (same < shorter_count && right[right_count] == wrong[wrong_count]) {
                right_count--
                wrong_count--
                shorter_count--
            }
            printf "%d in the place of %d\n", wrong_count - same, right_count - same
        }
    ' "$1" "$2"
}

list_changed_lines() {
    for right_program in "$1"/right/*.otk; do
        name=$(basename -- "$right_program")
        sed 's|  *// expect-error: E[0-9][0-9][0-9][0-9]$||' "$1/wrong/$name" > "$work/unmarked.otk"
        printf '%s: %s marker, %s\n' "$name" \
            "$(grep -c '// expect-error: E[0-9][0-9][0-9][0-9]$' "$1/wrong/$name")" \
            "$(count_changed_lines "$right_program" "$work/unmarked.otk")"
    done
}

expect 'T1 the same arguments give the same bytes' \
    "$(checksums "$typed_programs/first")" "$(checksums "$typed_programs/again")"
expect 'T2 another seed gives other bytes in every file' \
    '' "$({ checksums "$typed_programs/first"; checksums "$typed_programs/other-seed"; } | sort | uniq -d)"
expect 'T3 the bytes do not depend on the awk of the machine' \
    '1974277484 1672800' "$(cat "$typed_programs"/many/*/*.otk | cksum)"
expect_strict_arguments typed-programs T4 T5
expect 'T6 exactly the asked number of pairs is written' \
    'right:
program_1.otk
program_2.otk
program_3.otk

wrong:
program_1.otk
program_2.otk
program_3.otk' "$(cd "$typed_programs/first" && ls -A right wrong)"
expect 'T7 a wrong program is its twin with one other line and one marker' \
    '' "$(list_changed_lines "$typed_programs/many" | grep -E -v -x \
        'program_[0-9]+\.otk: 1 marker, (1 in the place of [01]|0 in the place of 1)')"

print_specification() {
    printf '# A specification\n\n## Appendix A: examples/lexer.otk\n\nA lexer.\n\n```\n'
    cat "$harness/../../examples/lexer.otk"
    printf '```\n'
    if [ "$1" = with-both-appendices ]; then
        printf '\n## Appendix B: examples/parser.otk\n\nA parser.\n\n```\n'
        cat "$harness/../../examples/parser.otk"
        printf '```\n'
    fi
}

expect_appendix_check() {
    output=$(sh "$harness/appendix-examples.sh" "$3")
    status=$?
    expect "$1" "$2" "$output
exit $status"
}

print_specification with-both-appendices > "$work/equal.md"
sed 's/pub struct Parser {/pub struct Parser  {/' "$work/equal.md" > "$work/changed.md"
print_specification with-lexer-only > "$work/without-parser.md"

expect_appendix_check 'A1 examples equal to the appendices pass' \
    'ok examples/lexer.otk
ok examples/parser.otk
exit 0' \
    "$work/equal.md"
expect_appendix_check 'A1 one changed character is found' \
    'ok examples/lexer.otk
FAIL examples/parser.otk: differs from its appendix
exit 1' \
    "$work/changed.md"
expect_appendix_check 'A2 a missing appendix is red' \
    'ok examples/lexer.otk
FAIL examples/parser.otk: the specification has no appendix with this program
exit 1' \
    "$work/without-parser.md"

mutated=$work/mutated
mkdir -p "$mutated/tests/harness" "$mutated/source"
cp "$harness/one-mutation.sh" "$mutated/tests/harness/one-mutation.sh"
printf 'red\ngreen\nblue' > "$mutated/source/colours.txt"
printf 'noon noon noon\n' > "$mutated/source/hours.txt"
printf 'a = bcc;\na = b.c*;\n&a\\n\nend\n' > "$mutated/source/signs.txt"
cat > "$mutated/source/sum.sh" <<'EOF'
#!/bin/sh
echo "the sum is $((1 + 2))"
EOF
chmod 755 "$mutated/source/sum.sh"
printf 'red\ngreen\nblue\n' > "$work/colours_of_another_repository.txt"
ln -s "$work/colours_of_another_repository.txt" "$mutated/source/link.txt"

write_mutation() {
    printf '%s\n%s\n--- old\n%s\n--- new\n%s\n--- end\n' "$2" "$3" "$4" "$5" > "$mutated/$1.mutation"
}

write_mutation grey source/colours.txt 'colours ... FAILED' green grey
write_mutation absent_text source/colours.txt 'colours ... FAILED' yellow grey
write_mutation text_that_overlaps source/hours.txt 'hours ... FAILED' 'noon noon' midnight
write_mutation same_text source/colours.txt 'colours ... FAILED' green green
write_mutation signs source/signs.txt 'signs ... FAILED' 'a = b.c*;
&a\n' '%s & \1

.*\n'
write_mutation sum source/sum.sh 'the sum is 4' '1 + 2' '2 + 2'
write_mutation outside ../colours_of_another_repository.txt 'colours ... FAILED' green grey
write_mutation link source/link.txt 'colours ... FAILED' green grey
write_mutation absent_file source/absent.txt 'colours ... FAILED' green grey
write_mutation no_expected_line source/colours.txt '' green grey
write_mutation no_old_text source/colours.txt 'colours ... FAILED' '' grey
sed '$d' "$mutated/grey.mutation" > "$mutated/no_end.mutation"
sed '/^--- new$/d' "$mutated/grey.mutation" > "$mutated/no_new_mark.mutation"
{ cat "$mutated/grey.mutation" && echo black; } > "$mutated/text_after_the_end.mutation"
untouched_sources=$(checksums "$mutated/source")

expect_mutation() {
    expect_script harness/one-mutation.sh "$1" "$2" mutated "$3" sh -c "$4"
}

expect_untouched_sources() {
    expect "$1" "$untouched_sources" "$(checksums "$mutated/source")"
}

kill_a_run() {
    (cd "$mutated" && sh tests/harness/one-mutation.sh grey.mutation sh -c "kill -KILL \$PPID") > "$work/killed" 2>&1
}

fail_as_expected='echo "colours ... FAILED"; exit 1'
in_place='one-mutation: the mutation of source/colours.txt is still in place, take it back with: sh tests/harness/one-mutation.sh restore
exit 2'
changed='one-mutation: source/colours.txt is not restored, it was changed after the mutation or cannot be written
its old text is in build/mutations/applied/original
take the mutation out by hand, then remove build/mutations/applied
exit 2'

expect_mutation 'M1 the command sees the new text' \
    'red
grey
blue
colours ... FAILED
caught: grey.mutation
exit 0' \
    grey.mutation "cat source/colours.txt; echo; $fail_as_expected"
expect_untouched_sources 'M2 a caught mutation leaves the old bytes'
(cd "$mutated" && sh tests/harness/one-mutation.sh grey.mutation exit 1) > "$work/word_of_the_shell" 2>&1
expect_untouched_sources 'M2 a command named like a word of the shell leaves the old bytes'

expect_mutation 'M3 a mutation that survives is red' \
    'not caught: grey.mutation: the command exited with 0
exit 1' \
    grey.mutation true
expect_untouched_sources 'M3 a mutation that survives leaves the old bytes'

expect_mutation 'M4 a command that fails for another reason catches nothing' \
    'the code does not compile
not caught: grey.mutation: the command exited with 101 without the text: colours ... FAILED
exit 1' \
    grey.mutation 'echo "the code does not compile"; exit 101'
expect_mutation 'M4 a line that only resembles the expected one catches nothing' \
    'colours are FAILED
not caught: grey.mutation: the command exited with 1 without the text: colours ... FAILED
exit 1' \
    grey.mutation 'echo "colours are FAILED"; exit 1'
expect_mutation 'M4 the expected line of a green command catches nothing' \
    'colours ... FAILED
not caught: grey.mutation: the command exited with 0
exit 1' \
    grey.mutation 'echo "colours ... FAILED"'

untouched_repository=$(checksums "$mutated")
expect_mutation 'M5 an old text that is absent is refused' \
    'one-mutation: the old text is not in source/colours.txt
exit 2' \
    absent_text.mutation 'touch ran'
expect_mutation 'M5 an old text that occurs twice is refused' \
    'one-mutation: the old text occurs more than once in source/hours.txt
exit 2' \
    text_that_overlaps.mutation 'touch ran'
expect_mutation 'M6 a new text equal to the old one is refused' \
    'one-mutation: the new text equals the old one
exit 2' \
    same_text.mutation 'touch ran'
expect_script harness/one-mutation.sh 'M7 a run without arguments is a usage error' \
    'one-mutation: a mutation and a command are required
exit 2' \
    mutated
expect_script harness/one-mutation.sh 'M7 a run without a command is a usage error' \
    'one-mutation: a mutation and a command are required
exit 2' \
    mutated grey.mutation
expect_script harness/one-mutation.sh 'M7 restore with an argument is a usage error' \
    'one-mutation: restore takes no arguments
exit 2' \
    mutated restore grey.mutation
expect_mutation 'M7 a missing mutation is a usage error' \
    'one-mutation: no such mutation: absent.mutation
exit 2' \
    absent.mutation 'touch ran'
for mutation in no_expected_line no_old_text no_new_mark no_end text_after_the_end; do
    expect_mutation "M7 $mutation is a usage error" \
        "one-mutation: not in the form of a mutation: $mutation.mutation
exit 2" \
        "$mutation.mutation" 'touch ran'
done
for path in ../colours_of_another_repository.txt source/link.txt source/absent.txt; do
    write_mutation path "$path" 'colours ... FAILED' green grey
    expect_mutation "M7 $path is refused" \
        "one-mutation: no such file in the repository: $path
exit 2" \
        path.mutation 'touch ran'
done
rm "$mutated/path.mutation"
expect 'M7 refused calls change nothing and run no command' \
    "$untouched_repository" "$(checksums "$mutated")"

expect_mutation 'M8 the texts are literal and may have several lines' \
    'a = bcc;
%s & \1

.*\n
end
signs ... FAILED
caught: signs.mutation
exit 0' \
    signs.mutation 'cat source/signs.txt; echo "signs ... FAILED"; exit 1'

kill_a_run
expect 'M9 a killed run leaves its mutation' \
    'red
grey
blue' "$(cat "$mutated/source/colours.txt")"
expect_mutation 'M9 the next run is refused while a mutation is in place' "$in_place" \
    signs.mutation 'touch ran'
expect_script harness/one-mutation.sh 'M10 restore takes back the mutation of a killed run' \
    'restored source/colours.txt
exit 0' \
    mutated restore
expect_untouched_sources 'M10 restore brings the old bytes back'
expect_script harness/one-mutation.sh 'M10 restore without a mutation says so' \
    'no mutation is in place
exit 0' \
    mutated restore
mkdir "$mutated/build/mutations/applied"
expect_script harness/one-mutation.sh 'M10 restore clears a run that was killed before its mutation' \
    'no mutation is in place
exit 0' \
    mutated restore
expect_mutation 'M10 a mutation runs again after restore' \
    'not caught: grey.mutation: the command exited with 0
exit 1' \
    grey.mutation true

changed_colours='red
grey
blue
black'
expect_changed_colours() {
    expect "$1 keeps the change" "$changed_colours" "$(cat "$mutated/source/colours.txt")"
    expect "$1 keeps the old text" 'red
green
blue' "$(cat "$mutated/build/mutations/applied/original")"
    rm -r "$mutated/build/mutations/applied"
    printf 'red\ngreen\nblue' > "$mutated/source/colours.txt"
}

add_black='printf "\nblack\n" >> source/colours.txt'
expect_mutation 'M11 a command that changes the file gives no verdict' \
    "colours ... FAILED
$changed" \
    grey.mutation "$add_black; $fail_as_expected"
expect_changed_colours 'M11 a command that changes the file'
kill_a_run
(cd "$mutated" && sh -c "$add_black")
expect_script harness/one-mutation.sh 'M11 restore refuses a file that was changed after the mutation' \
    "$changed" \
    mutated restore
expect_changed_colours 'M11 restore'
expect_mutation 'M11 a command that takes the mutation back gives no verdict' \
    'colours ... FAILED
one-mutation: the mutation of source/colours.txt was gone before the command ended, no verdict
exit 2' \
    grey.mutation "printf 'red\ngreen\nblue' > source/colours.txt; $fail_as_expected"

for signal in HUP INT TERM; do
    expect_mutation "M12 a run interrupted by $signal gives no verdict" \
        'one-mutation: interrupted, no verdict
exit 2' \
        grey.mutation "kill -$signal \$PPID; $fail_as_expected"
    expect_untouched_sources "M12 a run interrupted by $signal leaves the old bytes"
done

expect_mutation 'M13 the mutated file keeps its mode' \
    'the sum is 4
caught: sum.mutation
exit 0' \
    sum.mutation 'touch mark; sleep 1; source/sum.sh; exit 1'
expect 'M13 the restored file is newer than the mutated one and keeps its mode' \
    'source/sum.sh' "$(cd "$mutated" && find source/sum.sh -perm 755 -newer mark)"

expect_mutation 'M14 the output of the command is printed and the verdict is the last line' \
    'first
colours ... FAILED
caught: grey.mutation
exit 0' \
    grey.mutation 'echo first; printf "colours ... FAILED" >&2; exit 1'
expect_untouched_sources 'M14 all these runs leave the old bytes'

printf '%s failed\n' "$failed"
[ "$failed" -eq 0 ]
