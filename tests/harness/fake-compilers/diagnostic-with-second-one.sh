#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        "$correct" "$@"
        printf '%s\n' '{"code":"E0102","kind":"chained_comparison","severity":"error","file":"main.otk","line":1,"col":1,"message":"comparisons do not chain"}'
        exit 1
        ;;
    *) exec "$correct" "$@" ;;
esac
