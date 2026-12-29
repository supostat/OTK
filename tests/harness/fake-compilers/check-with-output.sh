#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        printf '{"code":"E0101","kind":"unexpected_token","severity":"error","file":"%s","line":1,"col":1,"message":"expected a declaration"}\n' "$3"
        exit 0
        ;;
    *) exec "$correct" "$@" ;;
esac
