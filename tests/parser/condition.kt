// Issues 1, 61, 76: a condition is the expression, without the parentheses.
fun w(a: Boolean, c: Boolean) {
    if (a) b
    while ((c)) {}
    do { } while (c)
    if (a) b; else c
}
