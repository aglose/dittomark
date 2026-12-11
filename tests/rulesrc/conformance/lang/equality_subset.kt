// equality.kt without a string holding a lone surrogate (the IR's strings are UTF-8).
// Equality (structural for strings, collections, pairs, ranges, data classes; IEEE for
// Double ==, Java equals inside collections), insertion order of sets and maps, `in`,
// indexing, `toString` of collections, `hashCode` as Java computes it, `compareTo`.
// The IR is built by hand in src/rulesrc/eval_conformance.rs (`equality`).

fun main() {
    println(listOf(1, 2, 3) == listOf(1, 2, 3))
    println(listOf(1, 2) == listOf(2, 1))
    println(setOf(1, 2) == setOf(2, 1))
    println(mapOf("a" to 1, "b" to 2) == mapOf("b" to 2, "a" to 1))
    println(setOf(3, 1, 3, 2))
    val m = mutableMapOf("x" to 1, "y" to 2)
    m["x"] = 10
    m["z"] = 3
    println(m)
    println(m["y"])
    println(m["nope"])
    println("b" in listOf("a", "b"))
    println(4 in setOf(1, 2))
    println("x" in m)
    println("ell" in "hello")
    println('z' in "hello")
    println(listOf(listOf(1), setOf("a"), mapOf(1 to null)))
    println(1 to "a")
    println((1 to 2) == (1 to 2))
    println("hello".hashCode())
    println(listOf(1, 2).hashCode())
    println((1 to 2).hashCode())
    println(setOf("a", "b").hashCode())
    println(mapOf("k" to 1).hashCode())
    println(true.hashCode())
    println(10000000000L.hashCode())
    println(1.5.hashCode())
    println((1..5) == (1..5))
    println((5..1) == (6..2))
    println("abc" == "ab" + "c")
    val n: String? = null
    println(n == null)
    println(listOf(1, 2)[1])
    println("hello"[1])
    println(0.0 == -0.0)
    println(listOf(0.0) == listOf(-0.0))
    println(listOf(0.0 / 0.0) == listOf(0.0 / 0.0))
    println("a".compareTo("c"))
    println(3.compareTo(5))
    println('a'.compareTo('d'))
    val list = mutableListOf(1)
    list += 2
    list[0] = 5
    list[1]++
    println(list)
    println("héllo😀".length)
    println("😀"[0] == '\uD83D')
}
