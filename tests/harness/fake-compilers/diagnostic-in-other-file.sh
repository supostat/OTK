#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        "$correct" "$@" | sed 's/lexer\.otk","line"/main.otk","line"/'
        exit 1
        ;;
    *) exec "$correct" "$@" ;;
esac
