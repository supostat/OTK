# shellcheck shell=sh
usage_error() {
    printf '%s: %s\n' "$generator" "$1" >&2
    cat >&2 <<EOT
usage: sh tests/$generator.sh <directory> <files> <seed>
  <directory>  an existing empty directory for the programs
  <files>      the number of $written, from 1 to 999999999
  <seed>       a whole number from 1 to 999999999; the same seed gives the same programs
exit codes: 0 the programs are written, 1 a program could not be written, 2 usage error
EOT
    exit 2
}

require_whole_number() {
    case $2 in
        '' | 0* | *[!0-9]* | ??????????*)
            usage_error "$1 is no whole number from 1 to 999999999: $2"
            ;;
    esac
}

require_generator_arguments() {
    generator=$1
    written=$2
    shift 2
    [ $# -eq 3 ] || usage_error 'a directory, a number of files and a seed are required'
    require_whole_number 'the number of files' "$2"
    require_whole_number 'the seed' "$3"
    [ -d "$1" ] || usage_error "no such directory: $1"
    [ -z "$(ls -A -- "$1")" ] || usage_error "the directory is not empty: $1"
}
