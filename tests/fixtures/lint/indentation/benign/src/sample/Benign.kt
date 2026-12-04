package sample

fun unit() {}
fun int(): Int = 1
class Benign {
    var x = 0
    fun g1() {
        val y = 1
            unit()
    }
    fun g2() {
        val y = 1
            int()
    }
    fun g3() {
        val y = 1
            println("a")
    }
    fun g4() {
        val y = 1
            x = 2
    }
    fun g5() {
        val y = 1
            "abc"
    }
    fun g6() {
        unit()
            unit()
    }
    fun g7() {
        x + 1
            unit()
    }
    fun g8() {
        if (x > 0) {
        }
            unit()
    }
    fun g9() {
        if (x > 0) unit()
            unit()
    }
    fun g10() {
        while (x > 0) unit()
            unit()
    }
    fun g11() {
        unit()
         unit()
    }
    fun g12() {
        x + 1
        // if (x)
            unit()
    }
    fun g12b() {
        x + 1
        // if (x)

            unit()
    }
    fun g16() {
        val y = 1
            x
    }
    fun g17() {
        do { unit() } while (x > 0)
            unit()
    }
    fun g18() {
        for (i in 0..1) unit()
            unit()
    }
    fun g19() {
        (x + 1)
            unit()
    }
    fun g20() {
        (if (x > 0) unit())
            unit()
    }
    fun g21() {
        x = 1
            unit()
    }
    fun g22() {
        x += 1
            unit()
    }
    fun g23() {
        val f = {
        }
            unit()
    }
    fun g24() {
        int() ?: 2
            unit()
    }
    fun g25() {
        x to 2
            unit()
    }
    fun g26() {
        x in 0..2
            unit()
    }
    fun g27() {
        x is Int
            unit()
    }
    fun g28() {
        val (a, b) = Pair(1, 2)
            unit()
    }
    fun g29() {
        fun loc() = 1
            unit()
    }
    fun g30() {
        class Loc
            unit()
    }
    fun g31() {
    x + 1
            unit()
    }
    fun g32() {
        x + 1
          unit()
    }
    fun g33() {
        x + 1
            unit()
        x + 1
                unit()
    }
}
