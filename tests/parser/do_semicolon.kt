// Issue 20: `do ;` has an empty body, and the `while` is a loop of its own.
fun f() {
    do ; while (true)
}
