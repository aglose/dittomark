package test.pkg

/** KDoc on same line */
fun documented(): Int {
    val x = 1
    return x
}

class CommentCases {
    /*
     * misaligned star 1
     * misaligned star 2
     */
    fun stars(): Int {
        /*
         * block comment before code
         */
        val x = 1
        return x
    }
}
