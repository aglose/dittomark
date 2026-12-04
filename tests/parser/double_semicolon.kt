// Issue 19: `;;` is one token, which no rule accepts as a separator.
fun f(a: Boolean) {
    if (a) b();;
}
