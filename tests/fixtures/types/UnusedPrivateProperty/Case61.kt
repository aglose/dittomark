package c61

class Driver {
    fun poll() = POLL + limit()

    private fun limit() = Nested.STEPS

    companion object {
        private const val POLL = 10
    }

    object Nested {
        const val STEPS = 12
    }
}
