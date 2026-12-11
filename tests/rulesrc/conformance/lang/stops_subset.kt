// stops.kt with `error(…)` for `throw IllegalStateException(…)` (no exception constructor rows).
// What the JVM throws where greenlight's evaluator stops: each line is the simple class name
// of the exception one function throws. The evaluator must stop with
// `StopKind::Exception(<that name>)` on the same function (src/rulesrc/eval_conformance.rs,
// `stops`). `try` itself is not in the language subset: only `main` here uses it.

class Holder {
    lateinit var s: String
}

enum class Color { RED }

fun npe(s: String?): String = s!!

fun cce(a: Any): String = a as String

fun nullCast(a: Any?): String = a as String

fun idx(xs: List<Int>): Int = xs[5]

fun div(a: Int, b: Int): Int = a / b

fun rem(a: Long, b: Long): Long = a % b

fun str(s: String): Char = s[10]

fun thrown(): Nothing = error("boom")

fun lateinitRead(): String = Holder().s

fun enumValue(): Color = Color.valueOf("PURPLE")

fun nullMember(s: String?): Int = s!!.length

fun report(f: () -> Any?) {
    try {
        f()
        println("no exception")
    } catch (e: Throwable) {
        println(e.javaClass.simpleName)
    }
}

fun main() {
    report { npe(null) }
    report { cce(1) }
    report { nullCast(null) }
    report { idx(mutableListOf(1, 2)) }
    report { div(1, 0) }
    report { rem(1L, 0L) }
    report { str("short") }
    report { thrown() }
    report { lateinitRead() }
    report { enumValue() }
    report { nullMember(null) }
}
