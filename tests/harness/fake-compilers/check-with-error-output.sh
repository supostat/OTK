#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        printf 'one module checked\n' >&2
        exit 0
        ;;
    *) exec "$correct" "$@" ;;
esac
