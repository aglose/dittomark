package cases

// Issue 35a: a declaration is not a branch.
fun g(a: Boolean) { if (a) val x = if (a) 1 }

// Issue 20: `do ;` has an empty body.
fun h() {
    do ; while (true)
}

// Issue 19: `;;` is not a separator.
fun k(a: Boolean) {
    if (a) h();;
}
