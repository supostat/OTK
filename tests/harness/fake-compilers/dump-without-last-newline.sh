#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    lex | parse) printf '%s' "$("$correct" "$@")" ;;
    *) exec "$correct" "$@" ;;
esac
