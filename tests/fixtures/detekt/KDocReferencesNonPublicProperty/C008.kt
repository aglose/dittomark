/**
 * [prop] - public property
 */
class Test {
    val prop: String = ""

    fun foo(): Int {
        val prop = 0
        return prop
    }

    companion object {
        fun foo(): Int {
            val prop = 0
            return prop
        }
    }
}
