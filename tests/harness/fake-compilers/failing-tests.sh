#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    test) exit 1 ;;
    *) exec "$correct" "$@" ;;
esac
