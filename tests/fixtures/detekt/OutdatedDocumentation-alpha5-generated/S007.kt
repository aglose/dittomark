package sfuzz

/**
 * Doc text.
 * @property c596
 * @deprecated old
 * [p622]
 */
class C595(private val c596: Int) {
    /**
     * Doc text see https://example.com
     * [p587]
     */
    fun f597() {}
    /**
     * Doc text
     */
    protected override var p598 by lazy { 1 }
    /**
     * Doc text
     * @param a601
     * [Companion.p605]
     */
    fun f599(a600: Int, a601: Int) {
        var p602 get() = 3
    }
}

/**
 * Doc text.
 * @param c610
 * [p621]
 */
class C609 internal constructor(protected val c610: Int) {
    protected fun f611() {}
    /**
     * Doc text see https://example.com
     * @param [c613
     * @param c614 desc
     * [c615 desc
     * [p638]
     */
    protected abstract class C612 private constructor(c613: Int, var c614: Int, c615: Int) {
        private interface C616 {
            public var p617 = 1
            /**
             * Doc text.
             * [p636]
             */
            var p618 by lazy { 1 }
            private var p619 by lazy { 1 }
        }
        protected var p620 by lazy { 1 }
    }
    /**
     * Doc text
     */
    var p621 by lazy { 1 }
}

private fun f622(a623: Int, a624: Int, a625: Int) {
    private fun f627(a628: Int, a629: Int) {}
}

/**
 * Doc text see https://example.com
 * [p640]
 */
var p638 get() = 3

/**
 * Doc text
 * [p651]
 * [Companion.p634]
 */
internal val p639 get() = 3

/**
 * Doc text
 * @deprecated old
 */
sealed class C640 internal constructor() {
    override var p641: Int = 2
}

public fun f642(a643: Int) {}

abstract class C644(internal var c645: Int) {
    private val p646 by lazy { 1 }
}
