#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    fmt) ;;
    *) exec "$correct" "$@" ;;
esac
