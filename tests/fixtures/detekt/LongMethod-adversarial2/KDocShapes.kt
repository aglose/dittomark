package fixtures.longmethod.adversarial2

// Doc comments of every shape, inside bodies: only the lines of their `/**` and `*/` count.

fun kdocSections() {
    /**
     * Summary.
     *
     * @constructor makes one
     * @property p a property
     * @param a a parameter
     * @sample fixtures.sample
     */
    println(1)
}

fun kdocCodeFence() {
    /**
     * ```
     * val x = 1
     *
     * ```
     *     indented code
     */
    println(1)
}

fun kdocLinks() {
    /**
     * See [kdocSections] and [the docs][kdocCodeFence] and [a.b.c].
     * [
     * ]
     */
    println(1)
}

fun kdocTagFirst() {
    /** @param a x
     * more */
    println(1)
    /**
     * @suppress */
    println(2)
    /**
     text without asterisks

     */
    println(3)
}

fun kdocTextOnLastLine() {
    /**
     * a
     * b */
    println(1)
    /** a
       b
       c */
    println(2)
}

fun kdocAsterisks() {
    /**
     ***
     ** two
     *
     */
    println(1)
    /*** three */
    /**** four
     */
    println(2)
}
