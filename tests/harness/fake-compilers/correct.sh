#!/bin/sh
unexpected_input() {
    printf 'correct.sh: unexpected input: %s\n' "$*" >&2
    exit 3
}

write_program() {
    printf '#!/bin/sh\n%s\n' "$2" > "$1"
    chmod +x "$1"
}

report_unexpected_token() {
    printf '{"code":"E0101","kind":"unexpected_token","severity":"error","file":"%s","line":2,"col":12,"message":"expected an expression, found )"}\n' "$1"
}

case $1 in
    build)
        case $(basename "$2") in
            hello.otk) write_program "$4" "printf 'hello\\n'" ;;
            three_lines.otk) write_program "$4" "printf 'one\\n\\nthree\\n'" ;;
            division.otk) write_program "$4" "printf 'division.otk:3: division by zero\\n' >&2; exit 101" ;;
            *) unexpected_input "$@" ;;
        esac
        ;;
    check)
        case ${3#*/tests/} in
            check-pass/constant.otk | check-pass/two_modules) exit 0 ;;
            compile-fail/two_modules)
                report_unexpected_token "$3/lexer.otk"
                ;;
            compile-fail/undeclared_effect.otk)
                printf '{"code":"E0301","kind":"effect_not_declared","severity":"error","file":"%s","line":4,"col":5,"message":"main calls \\"io.println\\"","fix":{"line":3,"insert":"@spec(needs: { io })"}}\n' "$3"
                ;;
            compile-fail/unexpected_token.otk)
                report_unexpected_token "$3"
                ;;
            *) unexpected_input "$@" ;;
        esac
        exit 1
        ;;
    fmt)
        sed 's/\([^ ]\)  */\1 /g' "$2" > "$2.formatted"
        mv "$2.formatted" "$2"
        ;;
    test) ;;
    lex)
        printf '%s\n' '1:1 KwPub' '1:5 KwConst' '1:11 Ident ANSWER' '1:17 Colon' '1:19 Ident i64' \
            '1:23 Assign' '1:25 Int 42' '1:27 Newline' '2:1 Eof'
        ;;
    parse) printf '(file (const pub ANSWER (type i64) (int 42)))\n' ;;
    *) unexpected_input "$@" ;;
esac
