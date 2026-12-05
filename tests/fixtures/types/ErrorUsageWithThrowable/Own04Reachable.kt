package own04

fun a(e: Exception, s: String) {
    error(s)
    error(e)
}

fun b(e: Exception) {
    error(e)
}

fun c(e: Exception) {
    if (e.message == null) error(e)
    error(e.cause ?: e)
}

fun d(e: Exception?) {
    if (e != null) error(e)
}

fun g(a: Any, th: Throwable?) {
    if (a is Throwable) error(a)
    if (th == null) return
    error(th)
}

fun h(a: Any) {
    if (a is Exception) {
        error(a)
    }
}

fun <T : Throwable> i(t: T) {
    error(t)
}

fun j(l: List<Exception>, m: Map<String, Throwable>) {
    error(l.first())
    error(l[0])
    error(m["a"])
    error(m.getValue("a"))
    error(m.values.first())
}

fun k(f: () -> Exception, g: (Int) -> Throwable) {
    error(f())
    error(g(1))
}

class Holder(val th: Throwable, val ex: Exception?) {
    fun l() {
        error(th)
    }

    fun m() {
        error(ex!!)
    }

    fun n() {
        error(this.th)
    }

    fun o() {
        error(ex ?: th)
    }
}

fun p(): Nothing = error(RuntimeException())
fun q() = error(Throwable())
fun r(x: Any) = error(x)
fun s(x: Nothing) = error(x)
fun t(x: Any?) = error(x)
fun u(x: CharSequence) = error(x)
fun v(x: StringBuilder) = error(x)
fun w(x: java.io.Serializable) = error(x)
fun x(x: Comparable<*>) = error(x)
