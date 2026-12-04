package fixtures.longmethod.adversarial2

fun before() {
    println(0)
}

// Comments nest: the inner `/**` opens a second level, and the file ends inside the first.
fun kdocNestedUnterminated() {
    /** a
     *  /** b */
    println(1)
}

fun after() {
    println(2)
}
