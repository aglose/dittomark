package cases

fun a() {
    if (x) { foo() } else { bar() }
    if (x) foo() else bar()
    if (x) foo()
    else bar()
    if (x) { foo()
    } else bar()
    if (x) {
        foo()
    } else if (y) { bar()
    } else {
        baz()
    }
    if (x) if (y) foo() else bar() else baz()
    if (x) /* c */ foo() else bar()
    if (x) foo() /* c */ else bar()
    if (x) foo() else /* c */ bar()
    if (x) { /* c */ foo()
    }
    if (x) {}
    else {}
    if (x) {
    } else { }
    val v = if (x) 1 else if (y) 2 else 3
    val w = if (x) 1
    else 2
    if (x) { // eol
        foo()
    }
}
