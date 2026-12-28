#!/bin/sh
set -u
LC_ALL=C
export LC_ALL

. "$(dirname -- "$0")/harness/compiler-checks.sh"

usage_error() {
    printf 'fmt-fixed-point: %s\n' "$1" >&2
    cat >&2 <<'EOF'
usage: sh tests/fmt-fixed-point.sh <compiler> <path>...
  <compiler>  path of the executable under test
  <path>      an .otk file or a directory that is searched for .otk files
exit codes: 0 every file passed, 1 a file failed or no file could be formatted, 2 usage error
EOF
    exit 2
}

sorts_names() {
    case $(absolute_path "$1") in
        "$tests_root"/fmt/*) return 0 ;;
        *) return 1 ;;
    esac
}

has_syntax_errors() {
    run_compiler parse "$1"
    [ $? -eq 1 ]
}

comments_of() {
    awk '
        {
            rest = $0
            while (match(rest, /"([^"\\]|\\.)*"|\047([^\047\\]|\\.)*\047|\/\/.*/)) {
                found = substr(rest, RSTART, RLENGTH)
                rest = substr(rest, RSTART + RLENGTH)
                if (found ~ /^\/\//) {
                    sub(/[ \t\r]+$/, "", found)
                    print found
                }
            }
        }
    ' "$1"
}

check_file() {
    require_success parse "$work/source.otk" || return 1
    cp "$work/stdout" "$work/source.tree"
    comments_of "$work/source.otk" > "$work/source.comments"
    cp "$work/source.otk" "$work/formatted.otk"
    require_success fmt "$work/formatted.otk" || return 1
    cp "$work/formatted.otk" "$work/formatted_twice.otk"
    require_success fmt "$work/formatted_twice.otk" || return 1
    require_equal "$work/formatted.otk" "$work/formatted_twice.otk" 'a second fmt changes the file' || return 1
    require_success parse "$work/formatted.otk" || return 1
    sorts_names "$1" && return
    require_equal "$work/source.tree" "$work/stdout" 'fmt changes the tree' || return 1
    comments_of "$work/formatted.otk" > "$work/formatted.comments"
    require_equal "$work/source.comments" "$work/formatted.comments" 'fmt changes the list of comments'
}

[ $# -ge 2 ] || usage_error 'a compiler and at least one path are required'
if [ ! -f "$1" ] || [ ! -x "$1" ]; then
    usage_error "no executable compiler at $1"
fi
compiler=$(absolute_path "$1")
shift

tests_root=$(absolute_directory "$(dirname -- "$0")")

for path in "$@"; do
    [ -e "$path" ] || usage_error "no such path: $path"
done

work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

for path in "$@"; do
    find "$path" -type f -name '*.otk'
done | sort -u > "$work/files"

passed=0
failed=0
skipped=0
while IFS= read -r file; do
    cp "$file" "$work/source.otk"
    if has_syntax_errors "$work/source.otk"; then
        skipped=$((skipped + 1))
    elif check_file "$file"; then
        passed=$((passed + 1))
    else
        failed=$((failed + 1))
        printf 'FAIL %s: %s\n' "$file" "$reason"
    fi
done < "$work/files"

printf '%s passed, %s failed, %s skipped\n' "$passed" "$failed" "$skipped"
[ "$passed" -gt 0 ] && [ "$failed" -eq 0 ]
