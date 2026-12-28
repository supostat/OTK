#!/bin/sh
case $1 in
    fmt) printf '// formatted\n' >> "$2" ;;
    *) exec "$(dirname "$0")/formatter-with-fixed-point.sh" "$@" ;;
esac
