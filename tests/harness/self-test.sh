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
generate typed-programs many 60 7

list_changed_lines() {
    for right_program in "$1"/right/*.otk; do
        name=$(basename -- "$right_program")
        sed 's|  *// expect-error: E[0-9][0-9][0-9][0-9]$||' "$1/wrong/$name" > "$work/unmarked.otk"
        printf '%s: %s marker, %s\n' "$name" \
            "$(grep -c '// expect-error: E[0-9][0-9][0-9][0-9]$' "$1/wrong/$name")" \
            "$(diff "$right_program" "$work/unmarked.otk" | grep '^[0-9]' | tr '\n' ' ')"
    done
}

expect 'T1 the same arguments give the same bytes' \
    "$(checksums "$typed_programs/first")" "$(checksums "$typed_programs/again")"
expect 'T2 another seed gives other bytes in every file' \
    '' "$({ checksums "$typed_programs/first"; checksums "$typed_programs/other-seed"; } | sort | uniq -d)"
expect 'T3 the bytes do not depend on the awk of the machine' \
    '1178767810 47253' "$(cat "$typed_programs"/first/*/*.otk | cksum)"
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
    '' "$(list_changed_lines "$typed_programs/many" | grep -v -x 'program_[0-9]*\.otk: 1 marker, [0-9]*[acd][0-9]* ')"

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

printf '%s failed\n' "$failed"
[ "$failed" -eq 0 ]
