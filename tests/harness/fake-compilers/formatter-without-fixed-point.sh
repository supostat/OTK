#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    fmt)
        cp "$2" "$2.before"
        "$correct" "$@"
        if cmp -s "$2" "$2.before"; then
            printf '// formatted again\n' >> "$2"
        fi
        rm "$2.before"
        ;;
    *) exec "$correct" "$@" ;;
esac
