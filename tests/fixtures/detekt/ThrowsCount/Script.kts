fun scriptFun(x: Int): Int {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalStateException()
}

val anon = /** doc */ fun(x: Int): Int {
    if (x == 1) throw IllegalStateException()
    if (x == 2) throw IllegalStateException()
    throw IllegalStateException()
}

class C {
    fun m(x: Int): Int {
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        throw IllegalStateException()
    }
}

run {
    fun inStatement(x: Int): Int {
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        throw IllegalStateException()
    }
}
