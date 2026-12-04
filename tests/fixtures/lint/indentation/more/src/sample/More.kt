package sample

class More(val a: Int) {
    var x = 0
    constructor() : this(1) {
        x + 1
            unit()
    }
    var p: Int = 0
        set(value) {
            x + 1
                field = value
        }
    fun m1() {
        x + 1
        /* c */ unit()
            unit()
    }
    fun m2() {
        x + 1
        // a comment
        fun loc() {}
            unit()
    }
    fun m3() {
        x + 1
        /** doc */
        val y = 2
            unit()
    }
    fun m4() {
        // comment
        val y = 1
            unit()
    }
    fun m5() {
        try {
        } finally {
            x + 1
                unit()
        }
    }
    fun m6() {
        when (x) {
            1 -> {
                if (x > 0) {
                    x + 1
                        unit()
                }
            }
        }
    }
    fun m7() {
        val r = object : Runnable {
            override fun run() {
                x + 1
                    unit()
            }
        }
    }
    fun m8(l: List<Int>) {
        l.forEach { i ->
            l.forEach {
                x + 1
                    unit()
                unit()
            }
            unit()
        }
    }
    fun m9() {
        x + 1
            unit(); x + 2
    }
    fun m10() {
        x + 1 ; x + 2
            unit()
    }
    fun m11() {
        if (x > 0) unit() else
        unit()
        if (x > 0)
        unit() else unit()
    }
    fun m12() {
        x +
          1
            unit()
    }
    fun m13() {
        val s = "a\tb"; val t = 1
            unit()
    }
    fun m14() {
        x + 1


            unit()
    }
    fun m15() {
        for (i in 0..1)
        if (x > 0) unit()
        while (x > 0)
        while (x > 0) unit()
    }
    fun m16() {
        x == 1 && x == 2 || x == 3 || x == 4
            unit()
    }
}
fun unit() {}
