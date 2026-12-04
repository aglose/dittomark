package adv

annotation class Ann

open class Base { open fun f() {} }

class Guards : Base() {
    fun annotatedGuard(x: Int?) {
        @Suppress("x") if (x == null) throw IllegalStateException()
        @Ann if (x == 1) { throw IllegalStateException() }
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun superFirst(x: Int?) {
        super.f()
        val y = x ?: throw IllegalStateException()
        if (y == 1) throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun firstThrowNotGuard(x: Int?) {
        if (x == null) { listOf(1).forEach { throw IllegalStateException() }; throw IllegalStateException() }
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun elvisInCall(x: Int?) {
        println(x ?: throw IllegalStateException())
        println(x ?: throw IllegalStateException())
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun elvisParenthesized(x: Int?) {
        val a = x ?: (throw IllegalStateException())
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun ifElseNotGuard(x: Int?) {
        if (x == null) throw IllegalStateException() else println()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun ifEmptyElse(x: Int?) {
        if (x == null) throw IllegalStateException() else ;
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun throwNotLast(x: Int?) {
        if (x == null) { throw IllegalStateException(); println() }
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun nestedThrow(x: Int?) {
        if (x == null) throw throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun destructuringStops(p: Pair<Int, Int>?) {
        val (a, b) = p ?: throw IllegalStateException()
        if (a == 1) throw IllegalStateException()
        throw IllegalStateException()
    }

    fun localFunStops(x: Int?) {
        fun g() {}
        if (x == null) throw IllegalStateException()
        if (x == 1) throw IllegalStateException()
        throw IllegalStateException()
    }

    fun guardWithReturnFirst(x: Int?): Int {
        if (x == null) return 0
        if (x == 1) throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }

    fun allGuards(x: Int?) {
        if (x == null) throw IllegalStateException()
        if (x == 1) throw IllegalStateException()
        if (x == 2) throw IllegalStateException()
        val y = x ?: throw IllegalStateException()
    }

    fun labeledGuard(x: Int?) {
        l@ if (x == null) throw IllegalStateException()
        throw IllegalStateException()
        throw IllegalStateException()
    }
}
