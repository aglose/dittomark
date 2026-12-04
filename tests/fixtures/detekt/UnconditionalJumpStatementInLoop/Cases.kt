package cases

fun f1() {
    for (i in 1..2) return
}

fun f2() {
    while (true) { return }
}

fun f3() {
    do { return } while(true)
}

fun f4() {
    for (i in 1..2) continue
}

fun f5() {
    while (true) { continue }
}

fun f6() {
    do { continue } while(true)
}

fun f7() {
    for (i in 1..2) break
}

fun f8() {
    while (true) { break }
}

fun f9() {
    do { break } while(true)
}

fun f10() {
    for (i in 1..2) {
        for (j in 1..2) {
            return
        }
    }
}

fun f11() {
    for (i in 1..2) {
        for (j in 1..2) {
            continue
        }
    }
}

fun f12() {
    for (i in 1..2) {
        for (j in 1..2) {
            break
        }
    }
}

fun f13() {
    for (i in 1..2) {
        if (i > 1) {
            return
        }
        if (i > 1) println() else return
    }
}

fun f14() {
    for (i in 1..2) {
        if (i > 1) {
            continue
        }
        if (i > 1) println() else continue
    }
}

fun f15() {
    for (i in 1..2) {
        if (i > 1) {
            break
        }
        if (i > 1) println() else break
    }
}

fun main16() {
    fun compute(i: Int) = null
    for (i in 1..5)
        return compute(i) ?: return
}

fun f17(): Int {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        return compute(i) ?: continue
    }
    return 0
}

fun f18(): Int {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        return compute(i) ?: break
    }
    return 0
}

fun f19(): Int {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        val int = compute(i) ?: return 0
        return int + 1
    }
    return 0
}

fun f20(): Int {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        val int = compute(i) ?: continue
        return int + 1
    }
    return 0
}

fun f21(): Int {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        val int = compute(i) ?: break
        return int + 1
    }
    return 0
}

fun f22() {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        compute(i) ?: return
    }
}

fun f23() {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        compute(i) ?: continue
    }
}

fun f24() {
    fun compute(i: Int): Int? = null
    for (i in 1..5) {
        compute(i) ?: break
    }
}

fun f25() {
    for (i in 1..2) {
        try {
            break
        } finally {
        }
    }
}

fun f26(): Int {
    for (i in 0 until 10) {
        val a = i * i
        if (a < 27) continue
        return a
    }
    return 0
}

fun g26(): Int {
    for (i in 0 until 10) {
        val a = i * i
        when {
            a < 27 -> continue
        }
        return a
    }
    return 0
}


fun <T> BlockingQueue<T>.pollEach(action: (T) -> Unit) {
    while (true) this.poll()?.let { action(it) } ?: break
}

fun main28() {
    val lastIndex = 3
    val cycles = intArrayOf(1, 2, 3, 4)
    outer@ while (true) {
        for (i in lastIndex downTo 0) {
            if (cycles[i] != 0) {
                continue@outer
            }
            println(cycles[i])
        }
        break
    }
}

fun main29() {
    val lastIndex = 3
    val cycles = intArrayOf(1, 2, 3, 4)
    outer@ while (true) {
        for (i in lastIndex downTo 0) {
            if (cycles[i] != 0) {
                continue@outer
            }
            println(cycles[i])
        }
        println("test")
        break
    }
}

fun main30() {
    val lastIndex = 3
    val cycles = intArrayOf(1, 2, 3, 4)
    outer@ while (true) {
        for (i in lastIndex downTo 0) {
            if (cycles[i] != 0) {
                println("not zero")
            }
            println(cycles[i])
        }
        break
    }
}

fun main31() {
    val lastIndex = 3
    val cycles = intArrayOf(1, 2, 3, 4)
    outer@ while (true) {
        break
        for (i in lastIndex downTo 0) {
            if (cycles[i] != 0) {
                continue@outer
            }
            println(cycles[i])
        }
    }
}

fun main32() {
    val lastIndex = 3
    val cycles = intArrayOf(1, 2, 3, 4)
    outer@ while (true) {
        inner@ for (i in lastIndex downTo 0) {
            if (cycles[i] != 0) {
                continue@inner
            }
            println(cycles[i])
        }
        break
    }
}

