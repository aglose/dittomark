package own.suppressanddoc

fun suppressed() {
    @Suppress("UNUSED_VARIABLE")
    val byCompilerName = 1

    @Suppress("unused")
    val byAlias = 1

    @Suppress("UnusedVariable")
    val byId = 1

    /** Mentions [kdocOnly]. */
    val documenting = 1
    val kdocOnly = 2
    println(documenting)
}

@Suppress("unused")
fun suppressedFunction() {
    val inSuppressed = 1
}

fun kdocLink() {
    val linked = 1
    /**
     * See [linked].
     */
    fun inner() = 2
    inner()
}
