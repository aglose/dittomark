package test.pkg

fun ifBracing(a: Boolean): Int {
    val v =
        if (a) {
            1
        } else {
            2
        }
    return v
}

fun multiIfElse(a: Boolean): Int {
    if (a) {
        return 1
    } else {
        return 2
    }
}

fun nestedIfWrap(a: Boolean, b: Boolean): Int {
    val v =
        if (a) {
            1
        } else if (b) {
            2
        } else {
            3
        }
    return v
}

fun multiLoops(n: Int) {
    for (i in 0..n) {
        println(i)
    }
    while (n > 0) {
        break
    }
    do {
        break
    } while (false)
}

fun whenBracing(x: Int): Int {
    val r =
        when (x) {
            1 -> {
                println(1)
                10
            }

            2 -> {
                20
            }

            else -> {
                30
            }
        }
    return r
}
