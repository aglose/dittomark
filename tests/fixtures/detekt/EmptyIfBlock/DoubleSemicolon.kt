package cases

// Not valid Kotlin: the lexer reads `;;` as one token, which is not a semicolon, and the parser
// has no use for it. Neither statement below is therefore followed by a lone semicolon.
fun doubleSemicolon(a: Boolean) {
    if (a) b();;
    if (a) ;;
    if (a) b() else ;;
}
