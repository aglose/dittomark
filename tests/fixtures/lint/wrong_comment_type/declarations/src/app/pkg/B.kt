/* @see first */

package test.pkg

interface I {
    /* @see ip */
    val ip: Int
    /* @see ivar */
    var ivar: Int
}
abstract class B {
    /* @see ab */
    abstract val ab: Int
    /* @see lz */
    val lz by lazy { 1 }
    /* @see fg */
    val fg = 1
        get() = field
    /* @see vs */
    var vs: Int
        get() = 1
        set(v) {}
    /* @see vg */
    var vg: Int = 0
        get() = 1
    /* @see pg */
    private val pg: Int
        /* @see pgget */
        get() = 1
    /* @see li */
    lateinit var li: String
    /* @see jf */
    @JvmField val jf = 1
    /* @see cv */
    private companion object
}
/* @see ext1 */
val Int.ext1: Int get() = 1
/* @see topget */
val topget: Int get() = 1
/* @see pcls */
private class PCls
class NoBody /* @see nb */
