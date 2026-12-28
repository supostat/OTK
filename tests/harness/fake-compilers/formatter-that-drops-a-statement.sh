#!/bin/sh
case $1 in
    fmt)
        sed '/^close/d' "$2" > "$2.formatted"
        mv "$2.formatted" "$2"
        ;;
    *) exec "$(dirname "$0")/formatter-with-fixed-point.sh" "$@" ;;
esac
