package own02

class IllegalStateException(val s: String = "")

fun f(a: Int) {
    if (a > 0) throw kotlin.IllegalStateException("x")
}

fun g(): Nothing = throw IllegalStateException("x") as Nothing

@Suppress("UseCheckOrError")
fun suppressed() {
    throw kotlin.IllegalStateException("x")
}

@Suppress("UseCheckOrError")
class SuppressedClass {
    fun m() {
        throw kotlin.IllegalStateException()
    }
}
