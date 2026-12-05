package c21

fun <T : List<Int>> f(t: T) = t.map { it }

fun <T> g(t: List<T>) = t.map { it }

fun <T> h(s: Set<T>) = s.map { it }

class Box<T>(val items: List<T>) {
    fun all() = items.map { it }
    fun each() = items.map { x -> x }
}
