// Safe calls and chains, elvis with `break` / `continue` / `return`, `as?`, `is` / `!is`,
// `!!`, `?.let`.
// The IR is built by hand in src/rulesrc/eval_conformance.rs (`nullsafety`).

class Node(val value: Int, val next: Node?)

fun len(s: String?): Int = s?.length ?: -1

fun sumUntilNull(xs: List<Int?>): Int {
    var s = 0
    for (x in xs) {
        val v = x ?: break
        s += v
    }
    return s
}

fun skipNulls(xs: List<Int?>): Int {
    var s = 0
    for (x in xs) {
        val v = x ?: continue
        s += v
    }
    return s
}

fun firstOrMinus(xs: List<String?>): String {
    for (x in xs) {
        val v = x ?: return "found null"
        println(v)
    }
    return "none"
}

fun main() {
    val n = Node(1, Node(2, null))
    println(n.next?.value)
    println(n.next?.next?.value)
    println(n.next?.next?.value ?: 0)
    println(len("abc"))
    println(len(null))
    println(sumUntilNull(listOf(1, 2, null, 4)))
    println(skipNulls(listOf(1, null, 3)))
    println(firstOrMinus(listOf("a", null, "b")))
    val any: Any = "str"
    println(any as? Int)
    println((any as? String) ?: "no")
    println(any is String)
    println(any !is Int)
    val maybe: String? = "x"
    println(maybe!!)
    println(maybe?.let { "got $it" })
    val none: String? = null
    println(none?.let { "got $it" })
    println(n.next!!.value)
    println(none as String?)
}
