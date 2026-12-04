package sfuzz

public fun f252(a253: Int, a254: Int, a255: Int) {
    private val p256 by lazy { 1 }
}

public fun f274(a275: Int) {}

public class C276() {
    /**
     * Doc text!
     * [a278
     * [p298]
     */
    fun f277(a278: Int, a279: Int, a280: Int) {}
    /**
     * Doc text see https://example.com
     */
    public fun f281() {
        class C296 private constructor(val c297: Int) {
            /**
             * Doc text.
             * @param a300
             * [p296]
             */
            fun f298(a299: Int, a300: Int) {}
            protected val p301 by lazy { 1 }
            public fun f302(a303: Int) {}
            /**
             * Doc text!
             */
            private open fun f304(a305: Int, a306: Int) {}
        }
    }
    /**
     * Doc text!
     * @param a308
     * @param a309]
     * [p311]
     * [Companion.p332]
     */
    override fun f307(a308: Int, a309: Int, a310: Int) {
        /**
         * Doc text!
         */
        var p311 by lazy { 1 }
    }
    companion object {
        /**
         * Doc text!
         * [a334
         * @deprecated old
         * [p352]
         */
        public override fun f333(a334: Int, a335: Int) {
            /**
             * Doc text see https://example.com
             * [c345]
             */
            class C343(override val c344: Int, val c345: Int)
        }
        protected data class C346 internal constructor(private val c347: Int, protected val c348: Int)
        var p349 by lazy { 1 }
        /**
         * Doc text!
         * [a351 desc
         * @deprecated old
         */
        fun <T> f350(a351: Int) {
            /**
             * Doc text
             * @deprecated old
             * [p368]
             * [Companion.p336]
             */
            fun f353(a354: Int) {}
        }
    }
}

/**
 * Doc text.
 * [c360
 * [c361 desc
 */
private sealed class C359(private val c360: Int, val c361: Int, protected val c362: Int) {
    /**
     * Doc text.
     * @deprecated old
     * [p354]
     * [Companion.p366]
     */
    val p363 = object { val inner363 = 1 }
    /**
     * Doc text.
     * [p375]
     */
    fun <T> f364(a365: Int) {}
}

protected class C366 internal constructor() {
    val p367 = object { val inner367 = 1 }
    var p368 get() = 3
}

/**
 * Doc text
 * [p367]
 */
val p369 = object { val inner369 = 1 }

/**
 * Doc text.
 * @param [c371 desc
 * [c372 desc
 */
data class C370(protected val c371: Int, internal var c372: Int) {
    internal fun <T> f373(a374: Int, a375: Int, a376: Int) {}
}

protected sealed class C377(var c378: Int, c379: Int, override val c380: Int) {
    abstract class C381(private val c382: Int, override val c383: Int) {
        protected override val p384 get() = 3
        public companion object C385 {
            val p386 by lazy { 1 }
            /**
             * Doc text see https://example.com
             */
            val p387 = object { val inner387 = 1 }
            fun <T> f388(a389: Int, a390: Int) {}
            /**
             * Doc text see https://example.com
             * @deprecated old
             */
            val p391 = object { val inner391 = 1 }
        }
    }
    private val p392 = 1
}
