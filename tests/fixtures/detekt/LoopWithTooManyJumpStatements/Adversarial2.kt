package cases

fun labeledInnerBody(xs: List<Int>) {
    for (x in xs) l@ for (y in xs) { if (y > 1) break; if (y > 2) continue }
    for (x in xs) @Suppress("x") while (x > 1) { if (x > 1) break; if (x > 2) continue }
}

fun inLambdas(xs: List<Int>) {
    for (x in xs) {
        run { if (x > 1) break }
        xs.forEach { if (it > 2) continue }
    }
    while (xs.isEmpty()) {
        val f = fun() { for (y in xs) break }
        if (xs.size > 1) break
    }
}

fun inTry(xs: List<Int>) {
    for (x in xs) {
        try {
            if (x > 1) break
        } catch (e: Exception) {
            continue
        } finally {
        }
    }
    do {
        val y = try { break } finally { }
    } while (xs.isEmpty())
}

fun inStrings(xs: List<Int>) {
    for (x in xs) {
        println("${if (x > 1) break else continue}")
    }
}

fun inWhenSubject(xs: List<Int?>) {
    for (x in xs) {
        when (val y = x ?: break) {
            else -> if (y > 2) continue
        }
    }
}

fun loopsInLoopRanges(xs: List<Int>) {
    for (x in xs) {
        for (y in xs.map { if (it > 1) break; it }) {
        }
        if (x > 1) continue
    }
}

class InClass(xs: List<Int>) {
    init {
        for (x in xs) {
            if (x > 1) break
            if (x > 2) continue
        }
    }

    val p: Int
        get() {
            while (true) {
                if (p > 1) break
                if (p > 2) break
            }
            return 1
        }
}

fun suppressedOnBody(xs: List<Int>) {
    for (x in xs) @Suppress("LoopWithTooManyJumpStatements") {
        if (x > 1) break
        if (x > 2) continue
    }
}
