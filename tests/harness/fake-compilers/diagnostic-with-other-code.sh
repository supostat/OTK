#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        "$correct" "$@" | sed 's/"code":"E[0-9]*"/"code":"E0199"/'
        exit 1
        ;;
    *) exec "$correct" "$@" ;;
esac
