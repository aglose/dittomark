package sfuzz

class C454 protected constructor(private val c455: Int, protected val c456: Int) {
    /**
     * Doc text
     */
    fun <T> f457() {
        class C461 protected constructor(override val c462: Int, override val c463: Int)
    }
    open object C464 {
        /**
         * Doc text!
         * [p484]
         * [Companion.p464]
         */
        val p465: Int = 2
        /**
         * Doc text!
         * @property c467]
         */
        enum class C466(override val c467: Int, override val c468: Int, private val c469: Int) {
            /**  * Doc text!  * @deprecated old  * [p480]  */ E470, /**  * Doc text see https://example.com  * [Companion.p465]  */ E471;
            /**
             * Doc text.
             */
            internal var p472 = object { val inner472 = 1 }
            protected fun f473(a474: Int) {
                /**
                 * Doc text.
                 * @param a477 desc
                 */
                internal fun f476(a477: Int, a478: Int) {}
            }
            private inner class C481(var c482: Int, protected val c483: Int, c484: Int)
            /**
             * Doc text
             */
            private val p485 = 1
        }
        internal abstract data class C486 private constructor(val c487: Int, override val c488: Int) {
            /**
             * Doc text
             */
            var p489: Int = 2
        }
    }
}

/**
 * Doc text see https://example.com
 * [c491]
 * [p475]
 */
protected enum class C490(override val c491: Int) {
    E492, E493, E494;
    /**
     * Doc text!
     * [p490]
     */
    public override var p495 by lazy { 1 }
}

/**
 * Doc text!
 * @property c497]
 * @param c498
 * @param c499
 */
class C496 internal constructor(internal var c497: Int, override val c498: Int, c499: Int) {
    private val p500 by lazy { 1 }
}

/**
 * Doc text!
 * @param c503 desc
 * [p540]
 */
private class C501 internal constructor(protected val c502: Int, private val c503: Int) {
    protected fun f504(a505: Int, a506: Int, a507: Int) {
        protected fun f509(a510: Int) {}
    }
    class C533 private constructor(private val c534: Int)
    protected val p535 = 1
}

/**
 * Doc text.
 * [Companion.p565]
 */
class C536() {
    /**
     * Doc text!
     * [p543]
     */
    protected var p537: Int = 2
    /**
     * Doc text see https://example.com
     * [c539 desc
     * [p566]
     * [Companion.p539]
     */
    protected abstract class C538(override val c539: Int) {
        val p540 = 1
        companion object {
            /**
             * Doc text
             * [p539]
             * [Companion.p552]
             */
            override var p542 = 1
        }
        internal fun f543(a544: Int, a545: Int) {}
        /**
         * Doc text!
         * @deprecated old
         */
        internal var p546 get() = 3
    }
    object C547 {
        enum class C548 protected constructor(internal var c549: Int, override val c550: Int, c551: Int) {
            E552, E553, E554;
            public fun f555(a556: Int, a557: Int) {}
            override abstract var p558: Int = 2
            internal fun f559(a560: Int, a561: Int) {}
        }
    }
}

/**
 * Doc text!
 */
protected annotation class C562

/**
 * Doc text see https://example.com
 */
private var p563 = 1

/**
 * Doc text.
 */
protected class C564() {
    /**
     * Doc text.
     * @param [T desc
     */
    fun <T> f565(a566: Int, a567: Int) {}
    private inner class C568 internal constructor(private val c569: Int) {
        /**
         * Doc text.
         * [Companion.p587]
         */
        internal sealed class C570 protected constructor() {
            /**
             * Doc text.
             * [p551]
             */
            internal annotation class C571
            /**
             * Doc text!
             * [p569]
             */
            fun f572(a573: Int) {}
            /**
             * Doc text see https://example.com
             * [Companion.p592]
             */
            private var p574 by lazy { 1 }
        }
        /**
         * Doc text!
         * [p582]
         * [Companion.p572]
         */
        class C575(c576: Int, override val c577: Int, internal var c578: Int)
        fun f579(a580: Int) {}
        /**
         * Doc text
         * [p592]
         */
        protected fun f581(a582: Int) {}
    }
    /**
     * Doc text!
     * @deprecated old
     * [p578]
     */
    override var p583 = 1
    /**
     * Doc text
     * [c585]
     * [c587 desc
     * @deprecated old
     */
    protected abstract class C584(protected val c585: Int, override val c586: Int, override val c587: Int) {
        /**
         * Doc text!
         * [Companion.p585]
         */
        public override val p588 get() = 3
        data class C589(val c590: Int) {
            private open companion object C591
            public class C592 private constructor(c593: Int, private val c594: Int)
        }
    }
}
