#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build)
        "$correct" "$@"
        printf 'exit 1\n' >> "$4"
        ;;
    *) exec "$correct" "$@" ;;
esac
