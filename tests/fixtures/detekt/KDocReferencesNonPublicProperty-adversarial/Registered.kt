package adv.reg

/**
 * [Inner], [Prim], [Sec], [lit], [Companion.c], [E.A], [entryProp], [loc], [d1], [O.x], [`quoted name`], [T]
 */
class T<T> {
    private val Inner = 1
    private class Inner constructor()

    private val Prim = 1
    private class Prim(x: Int)

    private val Sec = 1
    private class Sec {
        constructor()
    }

    private val lit = object {
        private val lit = 2
    }

    companion object {
        private val c = 3
    }

    private enum class E {
        A {
            private val entryProp = 4
        };
    }

    fun f() {
        val loc = 5
        val (d1, d2) = 1 to 2
    }

    private object O {
        private val x = 1
    }

    private val `quoted name` = 1

    private val T = 1
}

/**
 * [p], [q]
 */
class Ctor(private val p: Int, q: Int) {
    private val q = q
}

/**
 * [r]
 */
class Lambdas {
    private val r = 1
    val l = { r: Int -> r }
}

/**
 * [s]
 */
class ForLoop {
    private val s = 1
    fun f() { for (s in 0..1) {} }
}

/**
 * [u]
 */
class CatchParam {
    private val u = 1
    fun f() { try {} catch (u: Exception) {} }
}

/**
 * [w]
 */
class TypeParamTwin<w> {
    private val w = 1
}

/**
 * [v]
 */
class Setter {
    private val v = 1
    var z: Int = 0
        set(v) { field = v }
}

/**
 * [ta]
 */
class WithTypealias {
    private val ta = 1
}
typealias ta = Int

/**
 * [script]
 */
class Outer2 {
    inner class In {
        /** [deep] */
        inner class Deeper {
            private val deep = 1
        }
    }
}

/**
 * [ifun]
 */
interface IFace {
    private val ifun: Int get() = 1
    fun ifun() = 1
}
