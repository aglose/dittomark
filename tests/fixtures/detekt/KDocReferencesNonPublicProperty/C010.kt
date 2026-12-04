/**
 * [peek] - public fun
 * [Inner.innerPeek] - public fun
 * [Object.objectPeek] - public fun
 */
class Test {
    private var peek: Int = 0
    private var innerPeek: Int = 0
    private var objectPeek: Int = 0
    private var companionPeek: Int = 0
    fun peek() = 0
    inner class Inner {
        fun innerPeek() = 0
    }
    object Object {
        fun objectPeek() = 0
    }
}
