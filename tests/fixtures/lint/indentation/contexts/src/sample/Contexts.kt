package sample

fun unit() {}
fun int(): Int = 1
class A {
    var x = 0
    init {
        val y = 1
            unit()
    }
    val p: Int
        get() {
            val y = 1
                return 2
        }
    fun e1(l: List<Int>) {
        l.forEach {
            x + 1
                val q = 2
        }
        l.forEach {
            unit()
            if (x > 0)
            unit()
        }
        l.forEach {
            unit()
            return@forEach
        }
        l.forEach(fun(i: Int) {
            val y = 1
                unit()
        })
        l.forEach { i ->
            x + 1
                unit()
            unit()
        }
    }
    fun e2() {
        when (x) {
            1 -> {
                val y = 1
                    unit()
            }
        }
        try {
            val y = 1
                unit()
        } catch (e: Exception) {
            val y = 1
                unit()
        }
    }
    fun e3() {
        val y = 1; unit()
        val z = 1
            unit(); unit()
    }
    fun e4() {
        x + 1
        /** doc */
            val z = 2
    }
    fun e5() {
        x + 1
        // comment
            fun loc() {}
    }
    fun e6() {
        x + 1
            @Suppress("x") val z = 2
    }
    fun e7() {
        val y = listOf(1, 2, 3).map { it + 1 }.filter { it > 0 }
            unit()
    }
    fun e8() {
        val y = 1 +
            2
            unit()
    }
    fun e9() {
        x =
            2
            unit()
    }
    fun e10() {
        val ab = 1
            unit()
    }
    fun e11() {
        val abcdefghijk = "a.b"
            unit()
    }
    fun e12() {
        val abcdefg = "()()"
            unit()
    }
}
