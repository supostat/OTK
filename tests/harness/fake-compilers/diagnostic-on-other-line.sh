#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check)
        "$correct" "$@" | sed 's/"line":[0-9]*,"col"/"line":1,"col"/'
        exit 1
        ;;
    *) exec "$correct" "$@" ;;
esac
