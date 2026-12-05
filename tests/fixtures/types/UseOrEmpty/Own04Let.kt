package o4

class Named(val name: String, val tags: List<String>)

fun describe(n: Int): String = "n$n"
fun maybe(n: Int): String? = null
fun listOfIt(n: Int): List<Int> = listOf(n)

fun test(x: Int?, y: Named?, z: String?) {
    val a = x?.let { "a$it" } ?: ""
    val b = x?.let { it.toString() } ?: ""
    val c = x?.let { describe(it) } ?: ""
    val d = x?.let { maybe(it) } ?: ""
    val e = x?.let { listOfIt(it) } ?: emptyList()
    val f = x?.let { listOfIt(it) } ?: emptySet()
    val g = x?.let { return } ?: ""
    val h = x?.let { if (it > 0) "a" else "b" } ?: ""
    val i = y?.let { it.name } ?: ""
    val j = y?.let { it.tags } ?: emptyList()
    val k = y?.let { n -> n.tags.map { it.length } } ?: emptyList()
    val l = x.let { "a" } ?: ""
    val m = z?.let { it.length } ?: ""
    val n = x?.also { println(it) } ?: ""
    val o = x?.let { val s = "a$it"; s } ?: ""
    val p = x?.let { println(it) } ?: ""
    val q = x?.let { it } ?: ""
    val r = x?.let(::describe) ?: ""
    val s = (x?.let { "a$it" }) ?: ""
    val t = x?.let {
        "multi$it"
    } ?: ""
}
