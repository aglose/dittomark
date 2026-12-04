package fixtures.longmethod.adversarial.crlf

// This file has CRLF line endings.
fun crlf(a: Int) {
    /**
     * doc
     */
    fun nested() {
        println()
    }
    val s = """
        first

        ${a}
    """
    // comment

    println()
}

class Crlf {
    fun method() =
        1 +
            2
}
