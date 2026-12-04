fun top(a: Int) {
    if (a > 0) {
        if (a > 1) println()
    }
}

run {
    fun inStatement(a: Int) {
        if (a > 0) {
            if (a > 1) println()
        }
    }
}

if (true) {
    if (false) println()
}

val anon = fun(a: Int) {
    for (i in 0..a) {
        while (a > i) {}
    }
}

class C {
    fun member(a: Int) {
        when (a) {
            1 -> try {} finally {}
        }
    }
}
