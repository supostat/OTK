#!/bin/sh
set -u
LC_ALL=C
CDPATH=''
export LC_ALL

harness=$(cd -- "$(dirname -- "$0")/harness" && pwd -P) || exit 1
. "$harness/generator-arguments.sh"

require_generator_arguments random-programs programs "$@"

sources=$harness/random-programs
cd -- "$1" || exit 1
awk -v files="$2" -v seed="$3" \
    -f "$sources/main.awk" \
    -f "$sources/choices.awk" \
    -f "$sources/words.awk" \
    -f "$sources/tokens.awk" \
    -f "$sources/declarations.awk" \
    -f "$sources/specifications.awk" \
    -f "$sources/statements.awk" \
    -f "$sources/expressions.awk" \
    -f "$sources/matches.awk" \
    -f "$sources/source-text.awk" || exit 1
