@file:Suppress("unused")

package cases.complexinterface.defaults

// The default: more than 10 definitions is too many.

interface Ten { // allowed
    fun f1()
    fun f2()
    fun f3()
    fun f4()
    fun f5()
    val p1: Int
    val p2: Int
    val p3: Int
    val p4: Int
    val p5: Int
}

interface Eleven { // reported
    fun f1()
    fun f2()
    fun f3()
    fun f4()
    fun f5()
    val p1: Int
    val p2: Int
    val p3: Int
    val p4: Int
    val p5: Int
    fun f6() {}
}

interface TenAndPrivatesAndStatics { // 10: by default private and companion members do not count
    fun f1()
    fun f2()
    fun f3()
    fun f4()
    fun f5()
    val p1: Int
    val p2: Int
    val p3: Int
    val p4: Int
    val p5: Int
    private fun hidden1() {}
    private val hidden2: Int get() = 1

    companion object {
        fun s1() = 1
        fun s2() = 2
        const val C = 3
    }
}

interface ElevenOverloads { // reported: by default every overload counts
    fun f()
    fun f(a: Int)
    fun f(a: Int, b: Int)
    fun f(a: Int, b: Int, c: Int)
    fun f(a: String)
    fun f(a: String, b: Int)
    fun f(a: String, b: Int, c: Int)
    fun f(a: Long)
    fun f(a: Long, b: Int)
    fun f(a: Long, b: Int, c: Int)
    fun f(a: Double)
}

class Outer {
    /** At the name, not at the doc comment. */
    @Suppress("SomethingElse")
    private fun interface `Nested Eleven` { // reported
        fun f1()
        fun f2() {}
        fun f3() {}
        fun f4() {}
        fun f5() {}
        fun f6() {}
        fun f7() {}
        fun f8() {}
        fun f9() {}
        fun f10() {}
        fun f11() {}
    }

    @Suppress("ComplexInterface")
    interface Suppressed {
        fun f1()
        fun f2()
        fun f3()
        fun f4()
        fun f5()
        fun f6()
        fun f7()
        fun f8()
        fun f9()
        fun f10()
        fun f11()
    }

    abstract class ElevenInAClass {
        abstract fun f1()
        abstract fun f2()
        abstract fun f3()
        abstract fun f4()
        abstract fun f5()
        abstract fun f6()
        abstract fun f7()
        abstract fun f8()
        abstract fun f9()
        abstract fun f10()
        abstract fun f11()
    }
}
