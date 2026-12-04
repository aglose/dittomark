@file:Suppress("unused")

package cases.cognitive.defaults

// The default: more than 15 is too complex.

fun fifteen(a: Boolean, b: Boolean, list: List<Int>) { // 15: allowed
    for (i in list) { // +1
        if (a) { // +2
            while (b) { // +3
                if (i > 1) print(i) // +4
            }
        } else if (b) { // +1
            print(i)
        } else { // +1
            print(i)
        }
    }
    if (a && b || a) print(1) // +1 +2
}

fun sixteen(a: Boolean, b: Boolean, list: List<Int>) { // 16: reported
    for (i in list) { // +1
        if (a) { // +2
            while (b) { // +3
                if (i > 1) print(i) // +4
            }
        } else if (b) { // +1
            print(i)
        } else { // +1
            print(i)
        }
    }
    if (a && b || a) print(1) // +1 +2
    if (a) print(2) // +1
}

class Holder {
    fun `sixteen in a class`(a: Boolean, b: Boolean, list: List<Int>) { // 16
        list.forEach { i ->
            list.forEach { j ->
                when { // +3
                    i > j -> if (a) print(1) else print(2) // +4 +1
                    i < j -> for (k in list) print(k) // +4
                    else -> try { print(3) } catch (e: Exception) { print(4) } // +4
                }
            }
        }
    }

    /** A doc comment does not move the finding: it is at the name. */
    @Suppress("SomethingElse")
    private suspend inline fun <reified T> String?.generic(a: Boolean, b: Boolean, list: List<T>): Int { // 16
        outer@ for (i in list) { // +1
            for (j in list) { // +2
                if (a) continue@outer // +3 +1
                if (b) break@outer // +3 +1
                do { // +3
                    print(j)
                } while (a || b && a) // +2
            }
        }
        return 0
    }

    fun outerHolds(a: Boolean, list: List<Int>) { // 20: what the local function has, one level deeper
        fun localSixteen(a: Boolean, b: Boolean, list: List<Int>) { // never reported itself
            for (i in list) { // +2
                if (a) { // +3
                    while (b) { // +4
                        if (i > 1) print(i) // +5
                    }
                }
            }
            if (a && b || a) print(1) // +2 +2
            if (a) print(2) // +2
        }
    }

    val anonymous = fun(a: Boolean, b: Boolean, list: List<Int>) { // 16: `<no name provided>`, at `fun`
        for (i in list) { // +1
            if (a) { // +2
                while (b) { // +3
                    if (i > 1) print(i) // +4
                }
            } else if (b) { // +1
                print(i)
            } else { // +1
                print(i)
            }
        }
        if (a && b || a) print(1) // +1 +2
        if (a) print(2) // +1
    }

    @Suppress("CognitiveComplexMethod")
    fun suppressed(a: Boolean, b: Boolean, list: List<Int>) {
        for (i in list) {
            if (a) {
                while (b) {
                    if (i > 1) print(i)
                }
            } else if (b) {
                print(i)
            } else {
                print(i)
            }
        }
        if (a && b || a) print(1)
        if (a) print(2)
    }
}
