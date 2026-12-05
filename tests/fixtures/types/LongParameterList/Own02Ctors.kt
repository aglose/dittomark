package o2

class Six(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int)
class Seven(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
class Props(val a: Int, var b: Int, private val c: Int, d: Int, e: Int, f: Int, g: Int)
data class DataSeven(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int, val g: Int)
class Explicit private constructor(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
class Annotated @Suppress("x") constructor(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
class Defaults(a: Int = 1, b: Int = 2, c: Int = 3, d: Int = 4, e: Int = 5, f: Int = 6, g: Int = 7)
class Secondaries() {
    constructor(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) : this()
    constructor(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) : this()
    private constructor(a: String, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) : this()
}
data class DataSecondary(val a: Int) {
    constructor(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) : this(a)
}
enum class E(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int, val g: Int) {
    X(1, 2, 3, 4, 5, 6, 7)
}
sealed class S(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
abstract class A(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
open class Open(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
@JvmInline value class V(val a: Int)
class Outer {
    class Nested(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
    inner class Inner(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
    companion object {
        fun make(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) {}
    }
}
class Multi(
    a: Int,
    b: Int,
    c: Int,
    d: Int,
    e: Int,
    f: List<
        Int
    >,
    g: (Int) -> Unit,
)
@Suppress("LongParameterList")
class SuppressedClass(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int)
class Empty
class NoList()
