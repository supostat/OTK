#!/bin/sh
case $1 in
    parse)
        if grep -q '^broken' "$2"; then
            printf 'broken program\n' >&2
            exit 1
        fi
        sed '/^\/\//d; s/ *\/\/[^"]*$//; s/  */ /g' "$2"
        ;;
    fmt)
        {
            grep '^import ' "$2" | sort
            grep -v '^import ' "$2" | sed 's/  */ /g; s/[[:space:]]*$//'
        } > "$2.formatted"
        mv "$2.formatted" "$2"
        ;;
esac
