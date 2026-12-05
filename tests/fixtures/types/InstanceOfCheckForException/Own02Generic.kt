package own02

class Box<T>

fun <T : Exception> g(x: T) {
    try {
    } catch (e: Exception) {
        if (e is Box<*>) return
        if (e is Nothing) return
    }
}

inline fun <reified T : Exception> h() {
    try {
    } catch (e: Exception) {
        if (e is T) return
        val x = e as T
    }
}

class Wrap<T : Exception> {
    fun m() {
        try {
        } catch (e: Exception) {
            if (e is T) return
        }
    }
}

fun smart(a: Any) {
    try {
    } catch (e: Exception) {
        if (e is java.io.IOException && e.message != null) return
        val list = listOf(e as? RuntimeException, e as java.io.IOException)
    }
}
