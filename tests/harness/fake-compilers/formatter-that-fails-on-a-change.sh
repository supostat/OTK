#!/bin/sh
stable=$(dirname "$0")/formatter-with-fixed-point.sh
case $1 in
    fmt)
        cp "$2" "$2.before"
        "$stable" "$@"
        cmp -s "$2" "$2.before"
        ;;
    *) exec "$stable" "$@" ;;
esac
