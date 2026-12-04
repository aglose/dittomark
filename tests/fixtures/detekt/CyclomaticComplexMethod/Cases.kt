@file:Suppress("unused")

package cases.cyclomatic.defaults

// The default: more than 14 is too complex.

fun fourteen(x: Int, a: Boolean, b: Boolean, list: List<Int>): Int { // 14: allowed
    when (x) { // +5
        1 -> print(1)
        2 -> print(2)
        3 -> print(3)
        4 -> print(4)
        else -> print(5)
    }
    for (i in list) { // +1
        if (a && b) continue // +3
        if (a || b) break // +3
    }
    list.forEach { print(it) } // +1
    return x
}

fun fifteen(x: Int, a: Boolean, b: Boolean, list: List<Int>): Int { // 15: reported
    when (x) {
        1 -> print(1)
        2 -> print(2)
        3 -> print(3)
        4 -> print(4)
        else -> print(5)
    }
    for (i in list) {
        if (a && b) continue
        if (a || b) break
    }
    list.forEach { print(it) }
    return x ?: 0 // +1
}

fun singleWhen(x: Int) = when (x) { // 16: reported by default
    1 -> 1
    2 -> 2
    3 -> 3
    4 -> 4
    5 -> 5
    6 -> 6
    7 -> 7
    8 -> 8
    9 -> 9
    10 -> 10
    11 -> 11
    12 -> 12
    13 -> 13
    14 -> 14
    else -> 15
}

class Holder {
    /** A doc comment does not move the finding: it is at the name. */
    @Suppress("SomethingElse")
    internal fun `fifteen in a class`(x: Int?, a: Boolean, b: Boolean, list: List<Int>) { // 15
        try {
            while (a) { // +1
                do { // +1
                    if (a) print(1) else if (b) print(2) else print(3) // +2
                } while (a && b || a) // +2
            }
        } catch (e: IllegalStateException) { // +1
            x?.let { print(it) } // +1
        } catch (e: IllegalArgumentException) { // +1
            with(x) { print(this) } // +1
            x.apply { }.also { }.run { } // +3
        } finally {
            print(x ?: 0) // +1
        }
    }

    fun outerHolds(a: Boolean, list: List<Int>) { // 16: one for the local function, and what is in it
        fun localFifteen(x: Int, a: Boolean, b: Boolean, list: List<Int>): Int { // never reported itself
            when (x) {
                1 -> print(1)
                2 -> print(2)
                3 -> print(3)
                4 -> print(4)
                else -> print(5)
            }
            for (i in list) {
                if (a && b) continue
                if (a || b) break
            }
            list.forEach { print(it) }
            return x ?: 0
        }
    }

    val literal = object : Runnable {
        override fun run() { // in an object literal: no complexity at all, however much is in it
            val x = 1
            val a = true
            val b = false
            val list = listOf(1)
            when (x) {
                1 -> print(1)
                2 -> print(2)
                3 -> print(3)
                4 -> print(4)
                else -> print(5)
            }
            for (i in list) {
                if (a && b) continue
                if (a || b) break
            }
            list.forEach { print(it) }
            print(x ?: 0)
        }
    }

    val anonymous = fun(x: Int, a: Boolean, b: Boolean, list: List<Int>): Int { // 15: `<no name provided>`, at `fun`
        when (x) {
            1 -> print(1)
            2 -> print(2)
            3 -> print(3)
            4 -> print(4)
            else -> print(5)
        }
        for (i in list) {
            if (a && b) continue
            if (a || b) break
        }
        list.forEach { print(it) }
        return x ?: 0
    }

    @Suppress("CyclomaticComplexMethod")
    fun suppressed(x: Int, a: Boolean, b: Boolean, list: List<Int>): Int {
        when (x) {
            1 -> print(1)
            2 -> print(2)
            3 -> print(3)
            4 -> print(4)
            else -> print(5)
        }
        for (i in list) {
            if (a && b) continue
            if (a || b) break
        }
        list.forEach { print(it) }
        return x ?: 0
    }
}
