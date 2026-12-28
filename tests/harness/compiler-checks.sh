# shellcheck shell=sh
# shellcheck disable=SC2034,SC2154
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
