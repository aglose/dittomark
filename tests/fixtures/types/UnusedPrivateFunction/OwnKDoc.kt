package own.kdoc

/**
 * See [documented].
 */
class Doc {
    private fun documented() = 1

    /** Calls [alsoDocumented] and [Doc.overloaded]. */
    fun other() = 2

    private fun alsoDocumented() = 3

    private fun overloaded() = 4
    private fun overloaded(a: Int) = a
}
