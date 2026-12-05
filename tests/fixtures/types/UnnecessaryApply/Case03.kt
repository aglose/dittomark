package c3

val a: Any? = Any()
fun Any.b() = Unit

fun main() {
    a?.apply {
        b()
    }
}
