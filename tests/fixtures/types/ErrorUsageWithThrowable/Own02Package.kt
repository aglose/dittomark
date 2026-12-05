package own02

fun error(x: Any): Nothing = throw IllegalStateException()

fun f(e: Exception) {
    error(e)
    kotlin.error(e)
}
