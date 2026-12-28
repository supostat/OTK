#!/bin/sh
set -u
LC_ALL=C
export LC_ALL

usage_error() {
    printf 'appendix-examples: %s\n' "$1" >&2
    printf 'usage: sh tests/harness/appendix-examples.sh <general specification>\n' >&2
    exit 2
}

print_appendix_program() {
    awk -v heading_end=": examples/$2" '
        !in_program && /^## / {
            in_appendix = index($0, "## Appendix ") == 1 &&
                substr($0, length($0) - length(heading_end) + 1) == heading_end
        }
        in_appendix && /^```/ {
            if (in_program) exit
            in_program = 1
            next
        }
        in_program { print }
    ' "$1"
}

[ $# -eq 1 ] || usage_error 'exactly one specification is required'
[ -f "$1" ] || usage_error "no such file: $1"

examples=$(CDPATH='' cd -- "$(dirname -- "$0")/../../examples" && pwd -P) || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

status=0
for example in lexer.otk parser.otk; do
    print_appendix_program "$1" "$example" > "$work/program"
    if [ ! -s "$work/program" ]; then
        printf 'FAIL examples/%s: the specification has no appendix with this program\n' "$example"
        status=1
    elif ! cmp -s "$work/program" "$examples/$example"; then
        printf 'FAIL examples/%s: differs from its appendix\n' "$example"
        status=1
    else
        printf 'ok examples/%s\n' "$example"
    fi
done
exit "$status"
