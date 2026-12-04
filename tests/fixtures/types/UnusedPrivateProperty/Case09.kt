package c9

class UnusedPrivatePropertyPositive {
    private val unusedField = 5
    val publicField = 2
    private val clashingName = 4
    private fun unusedFunction() {
        val unusedLocal = 5
    }
}
