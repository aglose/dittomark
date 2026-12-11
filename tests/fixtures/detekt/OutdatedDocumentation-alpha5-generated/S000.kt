package sfuzz

/**
 * Doc text!
 * @deprecated old
 */
class C1() {
    private abstract fun <T> f2(a3: Int) {
        /**
         * Doc text.
         * @property c20]
         * @deprecated old
         */
        class C19 private constructor(c20: Int) {
            private companion object {
                /**
                 * Doc text!
                 * [Companion.p7]
                 */
                private fun f22() {}
                protected override abstract val p23 = 1
            }
            override fun f24(a25: Int, a26: Int) {
                protected fun f28() {}
            }
            protected override open fun f32(a33: Int, a34: Int, a35: Int) {
                class C43 private constructor(internal var c44: Int, private val c45: Int, var c46: Int) {
                    override fun f47(a48: Int, a49: Int) {}
                    interface C50
                    private fun f51(a52: Int, a53: Int) {}
                    /**
                     * Doc text see https://example.com
                     * [c55]
                     * @deprecated old
                     * [p73]
                     */
                    class C54(protected val c55: Int)
                }
            }
        }
    }
    override abstract val p56 get() = 3
    /**
     * Doc text
     * [p47]
     */
    protected override fun f57() {}
}

abstract class C58()

public fun f59(a60: Int, a61: Int) {}

private data class C62(var c63: Int, val c64: Int) {
    protected sealed class C65(var c66: Int, val c67: Int) {
        /**
         * Doc text.
         * [a69
         * [a70 desc
         * [p84]
         */
        fun <T> f68(a69: Int, a70: Int) {}
    }
    /**
     * Doc text
     * @deprecated old
     * [p73]
     */
    val p71 get() = 3
    /**
     * Doc text.
     */
    private var p72 = 1
    /**
     * Doc text
     */
    companion object C73
}

/**
 * Doc text.
 * @deprecated old
 * [Companion.p86]
 */
interface C74 {
    protected val p75 get() = 3
}

fun f76(a77: Int, a78: Int, a79: Int) {
    /**
     * Doc text see https://example.com
     * [p113]
     * [Companion.p90]
     */
    class C94() {
        /**
         * Doc text.
         * @param a96
         */
        private fun f95(a96: Int) {}
        /**
         * Doc text.
         * @param [a98
         * @deprecated old
         */
        protected fun f97(a98: Int) {}
    }
}

val p99 = object { val inner99 = 1 }

object C100 {
    /**
     * Doc text.
     * @param a102
     * [p89]
     */
    protected fun f101(a102: Int, a103: Int) {}
    /**
     * Doc text!
     * @deprecated old
     */
    val p104 by lazy { 1 }
}
