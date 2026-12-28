#!/bin/sh
correct=$(dirname "$0")/correct.sh
case $1 in
    build) exit 1 ;;
    *) exec "$correct" "$@" ;;
esac
