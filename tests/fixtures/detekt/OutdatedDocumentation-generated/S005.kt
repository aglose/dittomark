package sfuzz

/**
 * Doc text
 * [p391]
 */
val p393 by lazy { 1 }

protected var p394: Int = 2

/**
 * Doc text see https://example.com
 * [p386]
 */
annotation class C395

private data class C401 internal constructor(private val c402: Int, private val c403: Int) {
    public var p404 by lazy { 1 }
    /**
     * Doc text.
     * [a406 desc
     * @property a408
     * @property T desc
     */
    public fun <T> f405(a406: Int, a407: Int, a408: Int) {
        val p409 by lazy { 1 }
    }
    public val p434 = 1
}

/**
 * Doc text.
 * [a437 desc
 * @deprecated old
 * [p432]
 */
private fun f435(a436: Int, a437: Int) {}

protected interface C438

/**
 * Doc text
 * [p455]
 */
public class C439 protected constructor() {
    /**
     * Doc text!
     * @param [a443]
     * [p430]
     * [Companion.p460]
     */
    fun f440(a441: Int, a442: Int, a443: Int) {}
    override var p444 = 1
    fun <T> f445(a446: Int) {}
    /**
     * Doc text see https://example.com
     */
    private val p447 = object { val inner447 = 1 }
}

/**
 * Doc text.
 * @deprecated old
 * [p433]
 */
public annotation class C448
