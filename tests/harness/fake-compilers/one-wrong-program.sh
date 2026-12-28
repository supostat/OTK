#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build)
        "$correct" "$@"
        case $2 in
            */three_lines.otk) printf 'printf "extra\\n"\n' >> "$4" ;;
        esac
        ;;
    *) exec "$correct" "$@" ;;
esac
