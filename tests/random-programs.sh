#!/bin/sh
set -u
LC_ALL=C
CDPATH=''
export LC_ALL

usage_error() {
    printf 'random-programs: %s\n' "$1" >&2
    cat >&2 <<'EOT'
usage: sh tests/random-programs.sh <directory> <files> <seed>
  <directory>  an existing empty directory for the programs
  <files>      the number of programs, from 1 to 999999999
  <seed>       a whole number from 1 to 999999999; the same seed gives the same programs
exit codes: 0 the programs are written, 1 a program could not be written, 2 usage error
EOT
    exit 2
}

require_whole_number() {
    case $2 in
        '' | 0* | *[!0-9]* | ??????????*)
            usage_error "$1 is no whole number from 1 to 999999999: $2"
            ;;
    esac
}

[ $# -eq 3 ] || usage_error 'a directory, a number of files and a seed are required'
require_whole_number 'the number of files' "$2"
require_whole_number 'the seed' "$3"
[ -d "$1" ] || usage_error "no such directory: $1"
[ -z "$(ls -A -- "$1")" ] || usage_error "the directory is not empty: $1"

generator=$(cd -- "$(dirname -- "$0")/harness/random-programs" && pwd -P) || exit 1
cd -- "$1" || exit 1
awk -v files="$2" -v seed="$3" \
    -f "$generator/main.awk" \
    -f "$generator/choices.awk" \
    -f "$generator/words.awk" \
    -f "$generator/tokens.awk" \
    -f "$generator/declarations.awk" \
    -f "$generator/specifications.awk" \
    -f "$generator/statements.awk" \
    -f "$generator/expressions.awk" \
    -f "$generator/matches.awk" \
    -f "$generator/source-text.awk" || exit 1
