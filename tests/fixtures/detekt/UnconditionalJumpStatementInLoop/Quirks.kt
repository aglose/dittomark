package cases

fun emptyBodies() {
    for (i in 1..2);
    while (true);
    for (i in 1..2) {}
    do {} while (true)
}

fun notDirect() {
    for (i in 1..2) { foo@ return }
    for (i in 1..2) { @Suppress("x") return }
    for (i in 1..2) { (return) }
    for (i in 1..2) { run { return } }
    for (i in 1..2) { throw Exception() }
    for (i in 1..2) foo@ break
    for (i in 1..2) { { return } }
}

fun direct() {
    for (i in 1..2) { println(); println(); return }
    for (i in 1..2) { return; println() }
    while (true) return
    do return while (true)
    do break while (true)
    while (true) { /** kdoc */ break }
    while (true) {
        // comment
        continue
    }
    for (i in 1..2) { return@direct }
    for (i in 1..2) { break@nothing }
}

fun elvis(x: Int?): Int {
    for (i in 1..2) return x ?: break
    for (i in 1..2) return x ?: continue
    for (i in 1..2) return x ?: return 1
    for (i in 1..2) return (x ?: break)
    for (i in 1..2) return x ?: throw Exception()
    for (i in 1..2) { return x ?: (break) }
    for (i in 1..2) { return (x ?: 1) + (x ?: break) }
    for (i in 1..2) { return x ?: 1 ?: break }
    for (i in 1..2) { return x ?: break ?: 1 }
    for (i in 1..2) { return break ?: x }
    return 0
}

fun afterConditional(x: Int?): Int {
    // a return is not counted when anything before it holds a jump
    for (i in 1..2) {
        if (i > 1) break
        return 1
    }
    for (i in 1..2) {
        listOf(1).forEach { return@forEach }
        return 1
    }
    for (i in 1..2) {
        val y = x ?: return 2
        return 1
    }
    for (i in 1..2) {
        fun local() { return }
        return 1
    }
    // ... but a break or continue always is
    for (i in 1..2) {
        if (i > 1) return 3
        break
    }
    for (i in 1..2) {
        if (i > 1) break
        continue
    }
    // the earlier return hides behind its own earlier jump, so it is no jump, so the last one counts
    for (i in 1..2) {
        run {
            if (i > 1) break
            return 4
        }
        return 5
    }
    for (i in 1..2) {
        run {
            println()
            return 4
        }
        return 5
    }
    // the inner return is followed by an elvis jump: it is no jump statement
    for (i in 1..2) {
        run { return x ?: break }
        return 5
    }
    for (i in 1..2) {
        run { x ?: break }
        return 5
    }
    for (i in 1..2) {
        run { return x ?: 1 }
        return 5
    }
    for (i in 1..2) {
        println(); println()
        return 5
        return 6
    }
    for (i in 1..2) {
        run { foo(bar(return 7)) }
        return 5
    }
    for (i in 1..2) {
        run { foo(bar(x ?: continue), return 7) }
        return 5
    }
    for (i in 1..2) {
        when (x) {
            1 -> return 8
        }
        return 5
    }
    for (i in 1..2) {
        when (x ?: continue) {
            1 -> return 8
        }
        return 5
    }
    for (i in 1..2) {
        when (x) {
            foo(x ?: continue) -> return 8
        }
        return 5
    }
    for (i in 1..2) {
        if (x ?: break == 1) return 9 else return 10
        return 5
    }
    for (i in 1..2) {
        try { return 11 } catch (e: Exception) { return 12 } finally { }
        return 5
    }
    return 0
}

fun labels() {
    a@ for (i in 1..2) {
        continue@a
        break
    }
    a@ for (i in 1..2) {
        break
        continue@a
    }
    a@ for (i in 1..2) {
        if (i > 1) continue@a
        break
    }
    a@ for (i in 1..2) {
        if (i > 1) continue@b
        break
    }
    a@ for (i in 1..2) {
        if (i > 1) continue
        break
    }
    // only the first continue of a statement is looked at
    a@ for (i in 1..2) {
        if (i > 1) continue else continue@a
        break
    }
    a@ for (i in 1..2) {
        if (i > 1) continue@a else continue
        break
    }
    a@ b@ for (i in 1..2) {
        if (i > 1) continue@a
        break
    }
    a@ b@ for (i in 1..2) {
        if (i > 1) continue@b
        break
    }
    `a`@ for (i in 1..2) {
        if (i > 1) continue@a
        break
    }
    a@ for (i in 1..2) {
        if (i > 1) continue@`a`
        break
    }
    a@ for (i in 1..2) continue@a
    a@ for (i in 1..2) { continue@a }
    a@ while (true) {
        while (true) { continue@a }
        return
    }
    a@ while (true) {
        println()
        while (true) { if (true) continue@a }
        println()
        return
    }
    a@ do {
        if (true) continue@a
        break
    } while (true)
    val x = a@ for (i in 1..2) {
        if (i > 1) continue@a
        break
    }
    a@ (for (i in 1..2) {
        if (i > 1) continue@a
        break
    })
    a@ @Suppress("x") for (i in 1..2) {
        if (i > 1) continue@a
        break
    }
}

fun nesting() {
    for (i in 1..2) {
        for (j in 1..2) break
        while (true) { continue }
    }
    listOf(1).forEach {
        for (j in 1..2) return@forEach
    }
    val l = { for (j in 1..2) { return@l } }
}

@Suppress("UnconditionalJumpStatementInLoop")
fun suppressed() {
    for (i in 1..2) return
}

fun suppressedInside() {
    @Suppress("UnconditionalJumpStatementInLoop")
    for (i in 1..2) return
    for (i in 1..2) {
        @Suppress("UnconditionalJumpStatementInLoop")
        break
    }
}
