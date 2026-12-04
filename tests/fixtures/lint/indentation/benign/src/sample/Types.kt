package sample

class Types {
    var x = 0
    fun d1() {
        val y = 1
            for (i in 0..1) unit()
    }
    fun d2() {
        val y = 1
            while (x > 0) unit()
    }
    fun d3() {
        val y = 1
            if (x > 0) unit()
    }
    fun d4() {
        val y = 1
            when (x) { else -> unit() }
    }
    fun d5() {
        val y = 1
            try { unit() } finally {}
    }
    fun d6(): Int {
        val y = 1
            return 1
    }
    fun d7() {
        val y = 1
            throw Exception()
    }
    fun d8() {
        val y = 1
            val z = 2
    }
    fun d9() {
        val y = 1
            fun loc() {}
    }
    fun d11() {
        val y = 1
            this
    }
    fun d12() {
        val y = 1
            x++
    }
    fun d13() {
        val y = 1
            ++x
    }
    fun d13b() {
        val y = 1
            --x
    }
    fun d14() {
        val y = 1
            do { unit() } while (x > 0)
    }
    fun d16() {
        val y = 1
            x += 1
    }
    fun d17() {
        val y = 1
            object : Runnable { override fun run() {} }
    }
    fun d18() {
        val y = 1
            class Loc
    }
    fun d19() {
        val y = 1
            x == 1
    }
    fun d20() {
        val y = 1
            x.toString()
    }
    fun d23() {
        val y = 1
            x as Int
    }
    fun d24() {
        val y = 1
            !true
    }
    fun d25() {
        val y = 1
            (unit())
    }
    fun d26() {
        val y = 1
            l@ for (i in 0..1) unit()
    }
    fun d27() {
        val y = 1
            null
    }
    fun d28() {
        val y = 1
            l@ run { }
    }
    fun d29() {
        val y = run {
        }
            unit()
    }
    fun d30() {
        x = 1
            x = 2
    }
    fun d31() {
        x = 1
            unit()
    }
}
