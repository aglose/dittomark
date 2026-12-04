object O {
    @JvmStatic
    fun main(args: Array<String>) {
        throw IllegalStateException("x")
    }
}

fun main() {
    throw IllegalStateException("top")
}

val v = object {
    @JvmStatic fun main() { throw IllegalStateException("y") }
}

foo(object { @JvmStatic fun main() { throw IllegalStateException("z") } })

class C {
    companion object {
        @JvmStatic fun main() { throw Exception("c") }
    }
}

run {
    object P { @JvmStatic fun main() { throw Exception("d") } }
}

if (true) {
    object Q { @JvmStatic fun main() { throw Exception("e") } }
}

try {
    TODO()
} catch (e: Exception) {
    e.printStackTrace()
    throw e
} finally {
    throw Exception()
}

fun toString(): String = throw Exception()

class D {
    override fun toString(): String = throw Exception()
    fun f() {
        try {} catch (e: IllegalStateException) { throw IllegalStateException(e) }
    }
}
Thread.dumpStack()
throw NotImplementedError()
