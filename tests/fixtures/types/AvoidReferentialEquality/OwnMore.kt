package own2

class Base(open val v: String)
class Derived(override val v: String) : Base(v) {
    fun test(o: Base) = v === o.v
}
interface HasName { val name: String }
fun byInterface(a: HasName, b: String) = a.name === b
fun <T : CharSequence> bounded(a: T, b: T) = a === b
fun <T> unbounded(a: T, b: T) = a === b
fun <T : String> boundedString(a: T, b: T) = a === b
fun mapGet(m: Map<String, String>, b: String) = m["k"] === b
fun mapKeys(m: Map<String, Int>, b: String) = m.keys.first() === b
fun rangeCmp() {
    for (i in 1..3) {
        if (i === 2) println(i)
    }
}
val topLevel = "s"
val topOther = "t"
val top = topLevel === topOther
object Singleton {
    val s = "x"
    fun test(o: String) = s === o
}
fun chained(a: String, b: String) = a.lowercase().uppercase() === b
fun inferred() = run { "a" } === "b"
fun inferredLet(a: String?) = a?.let { it.trim() } === "b"
fun destructured(p: Pair<String, String>) {
    val (x, y) = p
    println(x === y)
}
fun withVal(a: String) {
    val b = a
    var c = "x"
    println(b === c)
    c = "y"
    println(c !== b)
}
fun whenSubject(a: String, b: String) = when {
    a === b -> 1
    else -> 2
}
fun readLine(): Boolean = readlnOrNull() === "q"
fun stringBuilder(sb: StringBuilder, b: String) = sb.toString() === b
fun nested(a: String, b: String) = (a === b) === true
