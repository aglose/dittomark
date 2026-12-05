package own.expectactual

expect class Platform {
    fun name(): String
}

actual class Platform {
    private fun helper() = 1
    private fun helper(a: Int) = a
    actual fun name() = "x".also { helper() }
}

private expect fun topExpect(): Int

private actual fun topExpect() = 1
