#!/bin/sh
set -u
LC_ALL=C
export LC_ALL

usage_error() {
    printf 'conformance: %s\n' "$1" >&2
    cat >&2 <<'EOF'
usage: sh tests/conformance.sh <compiler> <path>...
  <compiler>  path of the executable under test
  <path>      a case or a directory of cases inside tests/run-pass, tests/compile-fail,
              tests/panic, tests/fmt, tests/unit or tests/golden
exit codes: 0 every case passed, 1 a case failed or a path holds no cases, 2 usage error
EOF
    exit 2
}

absolute_directory() {
    (CDPATH='' cd -- "$1" && pwd -P)
}

absolute_path() {
    if [ -d "$1" ]; then
        absolute_directory "$1"
    else
        printf '%s/%s\n' "$(absolute_directory "$(dirname -- "$1")")" "$(basename -- "$1")"
    fi
}

suite_of() {
    case $1 in
        "$tests_root"/*)
            path_below_tests=${1#"$tests_root"/}
            printf '%s\n' "${path_below_tests%%/*}"
            ;;
    esac
}

golden_dump_of() {
    case ${1#"$tests_root"/golden/} in
        lex/*.otk) printf '%s\n' "${1%.otk}.tokens" ;;
        parse/*.otk) printf '%s\n' "${1%.otk}.tree" ;;
        *) printf '%s\n' "$1" ;;
    esac
}

list_cases() {
    case $1 in
        fmt)
            find "$2" -type f -name '*.otk' | sed 's/\.out\.otk$/.in.otk/'
            ;;
        golden)
            find "$2" -type f \( -name '*.otk' -o -name '*.tokens' -o -name '*.tree' \) |
                while IFS= read -r golden_file; do
                    golden_dump_of "$golden_file"
                done
            ;;
        *)
            find "$2" -type f -name '*.otk'
            ;;
    esac | sort -u
}

list_markers() {
    awk -v marker="// $1:" '{
        rest = $0
        while ((position = index(rest, marker)) > 0) {
            rest = substr(rest, position + length(marker))
            text = rest
            sub(/^ /, "", text)
            print NR ":" text
        }
    }' "$2"
}

count_lines() {
    awk 'END { print NR }' "$1"
}

first_difference() {
    diff "$1" "$2" | sed -n '1s/^\([0-9][0-9]*\).*/ at line \1/p'
}

require_equal() {
    if ! cmp -s "$1" "$2"; then
        reason="$3$(first_difference "$1" "$2")"
        return 1
    fi
}

run_compiler() {
    "$compiler" "$@" > "$work/stdout" 2> "$work/stderr" < /dev/null
}

require_success() {
    run_compiler "$@"
    compiler_status=$?
    if [ "$compiler_status" -ne 0 ]; then
        reason="$1 exited with $compiler_status"
        return 1
    fi
}

build_and_run() {
    rm -f "$work/program"
    require_success build "$1" -o "$work/program" || return 1
    if [ ! -x "$work/program" ]; then
        reason='build exited with 0 but left no program'
        return 1
    fi
    "$work/program" > "$work/stdout" 2> "$work/stderr" < /dev/null
    program_status=$?
}

require_program_status() {
    if [ "$program_status" -ne "$1" ]; then
        reason="the program exited with $program_status instead of $1"
        return 1
    fi
}

require_one_marker() {
    list_markers "$1" "$2" > "$work/markers"
    marker_count=$(count_lines "$work/markers")
    if [ "$marker_count" -ne 1 ]; then
        reason="needs exactly one // $1: marker, has $marker_count"
        return 1
    fi
    marker_line=$(sed 's/:.*//' "$work/markers")
    marker_text=$(sed 's/^[0-9]*://' "$work/markers")
}

run_run_pass_case() {
    list_markers expect-stdout "$1" | sed 's/^[0-9]*://' > "$work/expected"
    if [ ! -s "$work/expected" ]; then
        reason='has no // expect-stdout: marker'
        return 1
    fi
    build_and_run "$1" || return 1
    require_program_status 0 || return 1
    require_equal "$work/expected" "$work/stdout" 'standard output differs'
}

list_diagnostics() {
    json_text='"([^"\\]|\\.)*"'
    sed -n -E "s/^\\{ *\"code\": *\"([EW][0-9]+)\", *\"kind\": *$json_text, *\"severity\": *$json_text, *\"file\": *$json_text, *\"line\": *([0-9]+),.*/\\1 at line \\5/p" "$1"
}

run_compile_fail_case() {
    require_one_marker expect-error "$1" || return 1
    case $marker_text in
        E[0-9][0-9][0-9][0-9]) ;;
        *)
            reason="the // expect-error: marker holds no diagnostic code: $marker_text"
            return 1
            ;;
    esac
    run_compiler check --json "$1"
    compiler_status=$?
    diagnostic_count=$(count_lines "$work/stdout")
    if [ "$diagnostic_count" -ne 1 ]; then
        reason="check reported $diagnostic_count diagnostics instead of 1"
        return 1
    fi
    reported=$(list_diagnostics "$work/stdout")
    if [ "$reported" != "$marker_text at line $marker_line" ]; then
        reason="expected $marker_text at line $marker_line, got ${reported:-an unreadable diagnostic}"
        return 1
    fi
    if [ "$compiler_status" -ne 1 ]; then
        reason="check exited with $compiler_status instead of 1"
        return 1
    fi
}

run_panic_case() {
    require_one_marker expect-panic "$1" || return 1
    if [ -z "$marker_text" ]; then
        reason='the // expect-panic: marker holds no text'
        return 1
    fi
    build_and_run "$1" || return 1
    require_program_status 101 || return 1
    if ! grep -q -F -e "$marker_text" "$work/stderr"; then
        reason="standard error does not contain: $marker_text"
        return 1
    fi
}

run_fmt_case() {
    formatted=${1%.in.otk}.out.otk
    if [ "$formatted" = "$1.out.otk" ] || [ ! -f "$1" ] || [ ! -f "$formatted" ]; then
        reason='is not a pair of name.in.otk and name.out.otk'
        return 1
    fi
    cp "$1" "$work/formatted.otk"
    require_success fmt "$work/formatted.otk" || return 1
    require_equal "$formatted" "$work/formatted.otk" 'formatted text differs' || return 1
    cp "$formatted" "$work/formatted.otk"
    require_success fmt "$work/formatted.otk" || return 1
    require_equal "$formatted" "$work/formatted.otk" 'name.out.otk is not a fixed point, it changes'
}

run_unit_case() {
    if ! grep -q '^test "' "$1"; then
        reason='has no test block'
        return 1
    fi
    require_success test "$1"
}

run_golden_case() {
    path_below_golden=${1#"$tests_root"/golden/}
    case $path_below_golden in
        lex/*.tokens) dump_command=lex source_file=${1%.tokens}.otk ;;
        parse/*.tree) dump_command=parse source_file=${1%.tree}.otk ;;
        examples/*.tokens) dump_command=lex source_file=$repository_root/${path_below_golden%.tokens}.otk ;;
        examples/*.tree) dump_command=parse source_file=$repository_root/${path_below_golden%.tree}.otk ;;
        *)
            reason='is not a token dump or a tree dump of its directory'
            return 1
            ;;
    esac
    if [ ! -f "$source_file" ]; then
        reason='has no source file'
        return 1
    fi
    if [ ! -f "$1" ]; then
        reason='the dump is missing'
        return 1
    fi
    require_success "$dump_command" "$source_file" || return 1
    require_equal "$1" "$work/stdout" "$dump_command output differs"
}

run_case() {
    case $1 in
        run-pass) run_run_pass_case "$2" ;;
        compile-fail) run_compile_fail_case "$2" ;;
        panic) run_panic_case "$2" ;;
        fmt) run_fmt_case "$2" ;;
        unit) run_unit_case "$2" ;;
        golden) run_golden_case "$2" ;;
    esac
}

record_failure() {
    failed=$((failed + 1))
    printf 'FAIL %s: %s\n' "${1#"$repository_root"/}" "$2"
}

run_path() {
    list_cases "$1" "$2" > "$work/cases"
    if [ ! -s "$work/cases" ]; then
        record_failure "$2" 'holds no cases'
        return
    fi
    while IFS= read -r case_file; do
        if run_case "$1" "$case_file"; then
            passed=$((passed + 1))
        else
            record_failure "$case_file" "$reason"
        fi
    done < "$work/cases"
}

[ $# -ge 2 ] || usage_error 'a compiler and at least one path are required'
if [ ! -f "$1" ] || [ ! -x "$1" ]; then
    usage_error "no executable compiler at $1"
fi
compiler=$(absolute_path "$1")
shift

tests_root=$(absolute_directory "$(dirname -- "$0")")
repository_root=$(dirname -- "$tests_root")

for path in "$@"; do
    [ -e "$path" ] || usage_error "no such path: $path"
    case $(suite_of "$(absolute_path "$path")") in
        run-pass | compile-fail | panic | fmt | unit | golden) ;;
        *) usage_error "not inside a suite directory: $path" ;;
    esac
done

work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

passed=0
failed=0
for path in "$@"; do
    absolute_case_path=$(absolute_path "$path")
    run_path "$(suite_of "$absolute_case_path")" "$absolute_case_path"
done

printf '%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
