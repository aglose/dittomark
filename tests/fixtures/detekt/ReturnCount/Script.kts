fun scriptFun(x: Int): Int {
    if (x == 1) return 1
    if (x == 2) return 2
    return 3
}

val anon = /** doc */ fun(x: Int): Int {
    if (x == 1) return 1
    if (x == 2) return 2
    return 3
}

class C {
    fun m(x: Int): Int {
        if (x == 1) return 1
        if (x == 2) return 2
        return 3
    }
}

run {
    fun inStatement(x: Int): Int {
        if (x == 1) return 1
        if (x == 2) return 2
        return 3
    }
}
