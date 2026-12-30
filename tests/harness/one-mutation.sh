#!/bin/sh
set -u

root=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd -P) || exit 2
applied=build/mutations/applied
output=$root/build/mutations/last_output.txt

refuse() {
    printf 'one-mutation: %s\n' "$1" >&2
    exit 2
}

usage_error() {
    printf 'one-mutation: %s\n' "$1" >&2
    cat >&2 <<'EOF'
usage: sh tests/harness/one-mutation.sh <mutation> <command>...
       sh tests/harness/one-mutation.sh restore
  <mutation>  a file with one change of one source file, in this form:
                path of the source file from the root of the repository
                text that the command prints when it catches the change
                --- old
                text that occurs exactly once in the source file
                --- new
                text in its place
                --- end
  <command>   a check that passes without the change, it runs in the current directory
  restore     takes back the change of a run that was killed
exit codes: 0 the change was caught, or restore is done, 1 it was not caught, 2 no verdict
EOF
    exit 2
}

has_the_form_of_a_mutation() {
    awk '
        NR == 3 && $0 == "--- old" { form = form "o"; next }
        $0 == "--- new" { form = form "n"; next }
        $0 == "--- end" { form = form "e"; next }
        { form = form ($0 == "" ? "b" : "t") }
        END { exit form !~ /^tto[bt]*t[bt]*n[bt]*e$/ }
    ' "$1"
}

is_file_of_the_repository() {
    directory=$(CDPATH='' cd -- "$(dirname -- "$root/$1")" 2> /dev/null && pwd -P) || return 1
    case $directory/ in
        "$root"/*) [ -f "$root/$1" ] && [ ! -L "$root/$1" ] ;;
        *) return 1 ;;
    esac
}

print_mutated() {
    { cat "$2" && printf 'x'; } | LC_ALL=C awk '
        reads == "mutation" && ($0 == "--- old" || $0 == "--- new") { side = substr($0, 5); lines = 0; next }
        reads == "mutation" && $0 == "--- end" { side = ""; next }
        reads == "mutation" { text[side] = (lines++ ? text[side] "\n" : "") $0; next }
        { source = (FNR > 1 ? source "\n" : "") $0 }
        END {
            source = substr(source, 1, length(source) - 1)
            place = index(source, text["old"])
            if (!place) exit 3
            if (index(substr(source, place + 1), text["old"])) exit 4
            printf "%s", substr(source, 1, place - 1)
            printf "%s", text["new"]
            printf "%s", substr(source, place + length(text["old"]))
        }
    ' reads=mutation "$1" reads=source -
}

forget_the_mutation() {
    rm -rf "${root:?}/$applied"
}

refuse_the_mutation() {
    forget_the_mutation
    refuse "$1"
}

holds() {
    cmp -s "$root/$applied/$1" "$root/$path"
}

take_the_mutation_back() {
    trap '' HUP INT TERM
    if holds mutated; then
        cat "$root/$applied/original" > "$root/$path"
    fi
    if ! holds original; then
        refuse "$path is not restored, it was changed after the mutation or cannot be written
its old text is in $applied/original
take the mutation out by hand, then remove $applied"
    fi
    forget_the_mutation
}

give_no_verdict() {
    take_the_mutation_back
    refuse 'interrupted, no verdict'
}

restore() {
    if [ ! -f "$root/$applied/path" ]; then
        forget_the_mutation
        printf 'no mutation is in place\n'
        return
    fi
    path=$(cat "$root/$applied/path")
    take_the_mutation_back
    printf 'restored %s\n' "$path"
}

if [ "${1-}" = restore ]; then
    [ $# -eq 1 ] || usage_error 'restore takes no arguments'
    restore
    exit 0
fi

[ $# -ge 2 ] || usage_error 'a mutation and a command are required'
name=$1
shift
[ -f "$name" ] || usage_error "no such mutation: $name"
mutation=$(CDPATH='' cd -- "$(dirname -- "$name")" && pwd -P)/$(basename -- "$name")
has_the_form_of_a_mutation "$mutation" || usage_error "not in the form of a mutation: $name"
path=$(sed -n 1p "$mutation")
expected=$(sed -n 2p "$mutation")
is_file_of_the_repository "$path" || refuse "no such file in the repository: $path"

mkdir -p "$root/build/mutations" || exit 2
if ! mkdir "$root/$applied" 2> /dev/null; then
    refuse "the mutation of $(cat "$root/$applied/path") is still in place, take it back with: sh tests/harness/one-mutation.sh restore"
fi

trap '' HUP INT TERM
cp "$root/$path" "$root/$applied/original" || refuse_the_mutation "cannot copy $path"
print_mutated "$mutation" "$root/$applied/original" > "$root/$applied/mutated"
case $? in
    0) ;;
    3) refuse_the_mutation "the old text is not in $path" ;;
    4) refuse_the_mutation "the old text occurs more than once in $path" ;;
    *) refuse_the_mutation "cannot write the mutated text of $path" ;;
esac
if cmp -s "$root/$applied/original" "$root/$applied/mutated"; then
    refuse_the_mutation 'the new text equals the old one'
fi
printf '%s\n' "$path" > "$root/$applied/path" || refuse_the_mutation "cannot write to $applied"
if ! cat "$root/$applied/mutated" > "$root/$path"; then
    take_the_mutation_back
    refuse "cannot write $path"
fi

trap give_no_verdict HUP INT TERM
env "$@" > "$output" 2>&1
status=$?
trap '' HUP INT TERM

holds mutated
lost=$?
awk '{ print }' "$output"
take_the_mutation_back
[ "$lost" -eq 0 ] || refuse "the mutation of $path was gone before the command ended, no verdict"

if [ "$status" -eq 0 ]; then
    printf 'not caught: %s: the command exited with 0\n' "$name"
    exit 1
fi
if ! grep -q -F -e "$expected" "$output"; then
    printf 'not caught: %s: the command exited with %s without the text: %s\n' "$name" "$status" "$expected"
    exit 1
fi
printf 'caught: %s\n' "$name"
