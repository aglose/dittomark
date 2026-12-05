package own1

typealias Name = String

class Holder(val name: String, var nick: String?, val parts: List<String>) {
    fun same(other: Holder) = name === other.name
    fun sameNick(other: Holder) = nick === other.nick
    fun first(o: String) = parts[0] === o
    fun viaThis(o: Holder) = this === o
    fun viaIt() = parts.any { it === name }
    fun loop() {
        for (p in parts) {
            if (p === name) println(p)
        }
    }
    fun template(a: Int, b: String) = "x$a" === b
    fun concat(a: String, b: String) = a + b === b
    fun sub(a: String) = a.substring(1) === a
    fun trimmed(a: String) = a.trim() !== a
}

fun alias(a: Name, b: Name) = a === b
fun any(a: Any, b: Any) = a === b
fun smart(a: Any, b: String) = if (a is String) a === b else false
fun cs(a: CharSequence, b: String) = a === b
fun cmp(a: Comparable<String>, b: String) = a === b
fun generic(a: List<String>, b: String) = a[0] === b
fun nulls(a: String?, b: String?) = a === b
fun platform(b: String) = System.getProperty("x") === b
fun env(b: String) = System.getenv("x") === b
fun cast(a: Any, b: String) = (a as String) === b
fun safeCast(a: Any, b: String) = (a as? String) === b
fun elvis(a: String?, b: String) = (a ?: "") === b
fun ifExpr(c: Boolean, a: String, b: String) = (if (c) a else b) === b
fun many(a: String, b: String, c: String) = a === b && b === c
fun vararg(vararg xs: String) = xs[0] === xs[1]
fun array(xs: Array<String>) = xs[0] === xs[1]
fun lambda() = listOf("a").map { it === "a" }
fun lambda2(f: (String) -> Boolean) = f("a")
fun callLambda() = lambda2 { x -> x === "b" }
fun toStr(a: Any, b: String) = a.toString() === b
fun name(e: Enum<*>, b: String) = e.name === b
fun char(a: Char, b: Char) = a === b
fun intBox(a: Int?, b: Int?) = a === b
fun obj(a: Any?, b: Any?) = a === b
fun cls(a: Class<*>, b: Class<*>) = a === b
fun enumCmp(a: Thread.State, b: Thread.State) = a === b
