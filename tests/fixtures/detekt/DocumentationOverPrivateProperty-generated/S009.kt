package sfuzz

/**
 * Doc text.
 * @property c696]
 * [c697]
 */
public class C695(val c696: Int, var c697: Int) {
    private override fun <T> f698(a699: Int) {}
    class C700(val c701: Int) {
        private fun f702(a703: Int) {}
        fun f704(a705: Int) {
            private var p706 by lazy { 1 }
        }
        /**
         * Doc text see https://example.com
         * [Companion.p712]
         */
        class C710() {
            var p711 = object { val inner711 = 1 }
            abstract class C712()
            /**
             * Doc text
             * [p722]
             */
            public val p713: Int = 2
        }
    }
    internal var p714: Int = 2
}

protected annotation class C715

/**
 * Doc text see https://example.com
 */
public object C716

/**
 * Doc text see https://example.com
 */
sealed class C717 private constructor() {
    internal sealed class C718 protected constructor(internal var c719: Int, private val c720: Int) {
        private annotation class C721
        private fun f722(a723: Int, a724: Int, a725: Int) {}
        /**
         * Doc text
         * [p726]
         */
        internal var p726 get() = 3
    }
}

/**
 * Doc text see https://example.com
 * @deprecated old
 */
class C727(private val c728: Int) {
    /**
     * Doc text.
     */
    var p729 = object { val inner729 = 1 }
}

/**
 * Doc text!
 * @property c731
 * @param c732 desc
 * [Companion.p734]
 */
class C730 internal constructor(var c731: Int, override val c732: Int) {
    internal var p733 by lazy { 1 }
    sealed class C734() {
        override var p735: Int = 2
        /**
         * Doc text see https://example.com
         * [p752]
         */
        protected fun f736() {}
        /**
         * Doc text!
         * [Companion.p747]
         */
        private override val p737 = object { val inner737 = 1 }
    }
    protected override fun f738(a739: Int, a740: Int, a741: Int) {}
}

interface C742

private fun f743() {}
