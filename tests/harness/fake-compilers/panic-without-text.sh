#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build)
        "$correct" "$@"
        sed 's/division by zero/unknown cause/' "$4" > "$4.changed"
        cat "$4.changed" > "$4"
        rm "$4.changed"
        ;;
    *) exec "$correct" "$@" ;;
esac
