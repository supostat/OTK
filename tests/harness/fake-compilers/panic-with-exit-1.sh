#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build)
        "$correct" "$@"
        sed 's/exit 101/exit 1/' "$4" > "$4.changed"
        cat "$4.changed" > "$4"
        rm "$4.changed"
        ;;
    *) exec "$correct" "$@" ;;
esac
