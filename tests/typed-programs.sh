#!/bin/sh
set -u
LC_ALL=C
CDPATH=''
export LC_ALL

harness=$(cd -- "$(dirname -- "$0")/harness" && pwd -P) || exit 1
. "$harness/generator-arguments.sh"

require_generator_arguments typed-programs \
    'pairs of programs, right/program_<n>.otk and wrong/program_<n>.otk' "$@"

sources=$harness/typed-programs
cd -- "$1" || exit 1
mkdir right wrong || exit 1
awk -v files="$2" -v seed="$3" \
    -f "$sources/main.awk" \
    -f "$harness/random-programs/choices.awk" \
    -f "$sources/words.awk" \
    -f "$sources/word-lists.awk" \
    -f "$sources/source-text.awk" \
    -f "$sources/planted-errors.awk" \
    -f "$sources/type-rules.awk" \
    -f "$sources/declared-types.awk" \
    -f "$sources/standard-modules.awk" \
    -f "$sources/constants.awk" \
    -f "$sources/declared-sets.awk" \
    -f "$sources/functions.awk" \
    -f "$sources/function-pairs.awk" \
    -f "$sources/specifications.awk" \
    -f "$sources/wrong-sets.awk" \
    -f "$sources/scopes.awk" \
    -f "$sources/places.awk" \
    -f "$sources/values.awk" \
    -f "$sources/operators.awk" \
    -f "$sources/operations.awk" \
    -f "$sources/calls.awk" \
    -f "$sources/matches.awk" \
    -f "$sources/statements.awk" || exit 1
