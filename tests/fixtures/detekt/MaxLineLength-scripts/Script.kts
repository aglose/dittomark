import foo.bar

val top = 1
const val C = 2
val usesC = C
object O {
    val inObj = 1
    const val K = 1
    val usesK = K
}
internal class Internal {
    public class Nested
}
class Second {
    protected fun f() {}
}
abstract interface I {
    abstract fun g()
}
data public class D(val x: Int)
val r = 0..top - 1
val r2 = 0.rangeTo(top - 1)
fun f() {	val x = 1 }
"a string statement on its own line that is long enough lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum"
println("a call statement with a string that is long enough lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum")
val s = 1 // a long trailing comment on a script property here lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum
val raw = """
a raw string line in a script that is long enough lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum dolor sit amet lorem ipsum to report
"""
for (i in 0..top - 1) {	}
