package cases

fun forLoop(i: Int) {
    for (j in 1..2) {
        if (i > 1) {
            break
        } else {
            continue
        }
    }
}

fun whileLoop(i: Int) {
    while (i < 3) {
        if (i > 1) break else continue
    }
}

fun doLoop(i: Int) {
    do {
        if (i > 2) break else continue
    } while (i < 1)
}

fun onlyOneJump() {
    for (i in 1..2) {
        if (i > 1) break
    }
}

fun jumpsInNestedLoops() {
    for (i in 1..10) {
        if (i > 5) break
        // jump statements of the inner loop must not be counted in the outer loop
        while (i < 3) {
            if (i > 1) continue
        }
    }
}

fun three(i: Int) {
    for (j in 1..2) {
        if (i > 1) break
        if (i > 2) continue
        if (i > 3) break
    }
}

fun nestedBoth(i: Int) {
    for (j in 1..2) {
        if (i > 1) break
        if (i > 2) continue
        while (i < 3) {
            if (i > 1) continue
            if (i > 2) break
        }
    }
}

fun labeledFromInner(i: Int) {
    outer@ for (j in 1..2) {
        for (k in 1..2) {
            if (k > i) break@outer
            if (k < i) continue@outer
        }
    }
}

fun labeledFromInner2(i: Int) {
    outer@ for (j in 1..2) {
        if (j > i) break
        for (k in 1..2) {
            if (k > i) break@outer
        }
    }
}

fun labeledOuter(i: Int) {
    outer@ for (j in 1..2) {
        if (j > i) break@outer
        if (j < i) continue@outer
    }
}

fun inLambda(xs: List<Int>) {
    for (j in 1..2) {
        xs.forEach {
            if (it > 1) return@forEach
        }
        if (j > 3) break
    }
}

fun inWhen(i: Int) {
    for (j in 1..2) {
        when (i) {
            1 -> break
            2 -> continue
            else -> println()
        }
    }
}

fun noBraces(i: Int) {
    for (j in 1..2) if (i > 1) break else continue
    while (i < 3) if (i > 1) break else continue
    do if (i > 1) break else continue while (i < 3)
}

fun bodyIsLoop(i: Int) {
    for (j in 1..2) for (k in 1..2) { if (i > 1) break else continue }
    for (j in 1..2) while (i < 3) if (i > 1) break else continue
}

fun inCondition(i: Int?) {
    while (i ?: break > (i ?: continue)) {
        println()
    }
    do {
        println()
    } while (i ?: break > (i ?: continue))
    for (j in listOf(i ?: break, i ?: continue)) {
        println()
    }
}

fun inNestedCondition(i: Int?) {
    for (j in 1..2) {
        while (i ?: break > (i ?: continue)) {
            println()
        }
    }
}

fun inLocalFunction(i: Int) {
    for (j in 1..2) {
        fun local() {
            for (k in 1..2) {
                if (k > i) break
            }
        }
        val o = object {
            fun m(x: Int) {
                while (x > 1) {
                    if (x > 2) continue
                    if (x > 3) break
                }
            }
        }
        if (j > i) break
        if (j < i) continue
    }
}

fun elvisJumps(a: Int?, b: Int?) {
    for (j in 1..2) {
        val x = a ?: break
        val y = b ?: continue
        println(x + y)
    }
}

fun annotated(i: Int) {
    @Suppress("LoopWithTooManyJumpStatements")
    for (j in 1..2) {
        if (i > 1) break else continue
    }
}

@Suppress("LoopWithTooManyJumpStatements")
fun suppressed(i: Int) {
    for (j in 1..2) {
        if (i > 1) break else continue
    }
}

fun exactlyTwoAndThree(i: Int) {
    while (true) {
        if (i > 1) break
        if (i > 2) break
    }
    while (true) {
        if (i > 1) break
        if (i > 2) break
        if (i > 3) continue
    }
}
