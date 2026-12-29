#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    check) exit 1 ;;
    *) exec "$correct" "$@" ;;
esac
