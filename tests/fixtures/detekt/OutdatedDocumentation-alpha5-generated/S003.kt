package sfuzz

/**
 * Doc text see https://example.com
 * [p212]
 */
abstract class C191(internal var c192: Int) {
    internal var p193 get() = 3
}

annotation class C194

internal interface C197 {
    /**
     * Doc text.
     * @param [a199]
     * @property T
     * [p219]
     */
    internal override fun <T> f198(a199: Int) {}
    fun f200() {
        class C203 internal constructor(internal var c204: Int, protected val c205: Int) {
            override var p206 = object { val inner206 = 1 }
            /**
             * Doc text.
             * @param a208
             * @property T
             * [p221]
             */
            fun <T> f207(a208: Int, a209: Int) {}
            /**
             * Doc text
             * @param [a211 desc
             * [p205]
             */
            public override fun f210(a211: Int) {}
        }
    }
    fun f212(a213: Int, a214: Int) {}
    /**
     * Doc text!
     * @property a216
     * @property a217 desc
     * [p218]
     */
    internal fun f215(a216: Int, a217: Int) {}
}

public var p218 get() = 3

/**
 * Doc text!
 * @param a220 desc
 * @param a221]
 * @deprecated old
 * [p228]
 */
internal fun f219(a220: Int, a221: Int) {}

/**
 * Doc text!
 */
public class C222() {
    /**
     * Doc text!
     */
    internal annotation class C223
    protected object C224 {
        /**
         * Doc text see https://example.com
         * @param c226
         * @param [c227
         * @deprecated old
         * [p229]
         */
        protected class C225 internal constructor(internal var c226: Int, override val c227: Int, c228: Int) {
            /**
             * Doc text see https://example.com
             * @param a231 desc
             * @param [a232]
             * [p249]
             * [Companion.p225]
             */
            fun f229(a230: Int, a231: Int, a232: Int) {}
            /**
             * Doc text
             */
            fun f233(a234: Int) {
                /**
                 * Doc text see https://example.com
                 * @property a237
                 * @param [a238
                 */
                private fun f236(a237: Int, a238: Int, a239: Int) {}
            }
            internal interface C241
            private fun <T> f242(a243: Int) {}
        }
        val p244 = 1
    }
    /**
     * Doc text!
     * [p236]
     */
    private fun f245(a246: Int, a247: Int) {}
}

var p248 = object { val inner248 = 1 }

/**
 * Doc text.
 * @deprecated old
 * [Companion.p234]
 */
abstract class C249(val c250: Int) {
    public val p251 by lazy { 1 }
}
