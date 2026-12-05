package p9

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()

fun e1(x: String?) {
    never()
    if (x == null) return
    x!!
}

fun e2(x: String?) {
    never()
    if (x != null) { x!! }
}

fun e3(x: String?) {
    never()
    x ?: return
    x!!
}

fun e4(x: String?) {
    never()
    x!!
    x!!
}

fun e5(x: String?): Int {
    return 1
    x?.length
    val s = "a"
    s?.length
    s ?: "b"
    use(s ?: "c")
    use(s?.length)
    use(s!!)
}

fun e6(x: String?) {
    never()
    if (x == null) never()
    x!!
}

fun e7(x: String?) {
    never()
    while (x == null) { bar() }
    x!!
}

fun e8(x: String?) {
    never()
    if (x == null) { return } else { bar() }
    x!!
}

fun e9(x: String?) {
    if (x == null) {
        never()
        return
    }
    x!!
}

fun e10(x: String?) {
    if (cond()) {
        never()
        if (x == null) return
    } else {
        if (x == null) return
    }
    x!!
}

fun e11(x: String?) {
    if (cond()) {
        never()
        x!!
    }
    x!!
}

fun e12(x: String?) {
    never()
    val y = x ?: return
    x!!
    use(y)
}

fun e13(x: Any?) {
    never()
    if (x !is String) return
    use(x.length)
}

fun e14(x: String?) {
    never()
    require(x != null)
    x!!
}

fun e15(x: String?) {
    never()
    when (x) {
        null -> return
        else -> bar()
    }
    x!!
}
