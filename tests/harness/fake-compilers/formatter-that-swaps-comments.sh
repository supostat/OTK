#!/bin/sh
case $1 in
    fmt)
        {
            grep '^//' "$2" | sort
            grep -v '^//' "$2"
        } > "$2.formatted"
        mv "$2.formatted" "$2"
        ;;
    *) exec "$(dirname "$0")/formatter-with-fixed-point.sh" "$@" ;;
esac
