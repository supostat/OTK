#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build)
        "$correct" "$@"
        printf 'printf "extra\\n"\n' >> "$4"
        ;;
    *) exec "$correct" "$@" ;;
esac
