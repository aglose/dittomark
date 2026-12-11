// Calls the rows decide by name on a receiver lowering does not type (a property read): `contains`,
// `isEmpty`, `toString`; and `Map.forEach` with one `Map.Entry`, a destructured entry, and two
// parameters (Java's `Map.forEach(BiConsumer)`), in a `LinkedHashMap`'s order.

class Holder(val name: String, val xs: List<Int>, val counts: Map<String, Int>)

fun main() {
    val h = Holder("FileA.kt", listOf(3, 1, 2), mapOf("b" to 2, "a" to 1, "c" to 3))
    println(h.name.contains('/'))
    println(h.name.contains("File"))
    println(h.xs.contains(2))
    println(h.counts.contains("a"))
    println(h.name.isEmpty())
    println(h.xs.isEmpty())
    println(h.xs.toString())
    println(h.counts.toString())
    println(h.name.length.toString())
    h.counts.forEach { println("${it.key}=${it.value}") }
    h.counts.forEach { (k, v) -> println("$k:$v") }
    h.counts.forEach { k, v -> println("$k->$v") }
    val seen = mutableListOf<String>()
    h.counts.forEach { k, _ -> seen.add(k) }
    println(seen)
}
