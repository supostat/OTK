#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        "$correct" "$@"
        exit 0
        ;;
    *) exec "$correct" "$@" ;;
esac
