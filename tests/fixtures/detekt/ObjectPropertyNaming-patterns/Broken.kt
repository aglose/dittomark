package broken

// Not valid Kotlin: what the rule does with properties the parser could not finish.
object Holder {
    val = 1
    val : Int = 2
    private val : Int = 3
    const val : Int = 4
    private val = 5
    const val = 6
    val String. = 7
    val <T> = 8
    val
        _nextLine = 1
    private val
        __nextLineTyped: Int = 1
    val _afterBroken = 3
}

class Member {
    val = 1
    var : Int

    companion object {
        /** KDoc. */
        @Suppress("x")
        val = 1

        // comment
        private val = 2
    }
}
