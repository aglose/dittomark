package cases.more

class R1(val a: Int, val b: Int) { override fun equals(other: Any?) = a == other; override fun hashCode() = this.b }
class R2(val a: Int, val b: Int) { override fun equals(other: Any?) = "$a" == other; override fun hashCode() = "${b}".hashCode() }
class R4(val a: Int, vararg val b: Int) { override fun equals(other: Any?) = a == other; override fun hashCode() = b.size }
class R5(private val a: Int, @Suppress("x") val b: Int, c: Int) {
    val d get() = 1
    lateinit var e: String
    private val f by lazy { 1 }
    override fun equals(other: Any?) = a == other && d == other && c == other
    override fun hashCode() = b + e.length + f + c
}
class R6<a>(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean { val x: a? = null; return true }
    override fun hashCode() = b
}
class R8(val a: Int, val b: Int) { override fun equals(other: Any?) = other?.a == 1; override fun hashCode() = this::b.hashCode() }
class R9(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean { a@ for (i in 1..2) { break@a }; return true }
    override fun hashCode() = b
}
class R10(val a: Int, val b: Int) { override fun equals(other: Any?) = `a` == other; override fun hashCode() = b }
class R11(val `a b`: Int, val b: Int) { override fun equals(other: Any?) = `a b` == other; override fun hashCode() = b }
class R12(val a: Int, val b: Int) { override fun equals(other: Any?) = this@R12.a == other; override fun hashCode() = super<Any>.hashCode() + b }
class R14(val a: Int, val b: Int) { override fun equals(other: Any?) = other is R14 && a == other.a; override fun hashCode() = a.b.hashCode() }
class R16(val a: Int, val b: Int, val c: Int) {
    override fun equals(other: Any?) = when (other) { is a -> true; in b -> false; else -> false }
    override fun hashCode() = c
}
class R17(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean { val a = 1; return true }
    override fun hashCode() = b
}
class R18(val a: Int, val b: Int, val c: Int, val d: Int) {
    override fun equals(other: Any?): Boolean { a += 1; b[0]; c(); return true }
    override fun hashCode() = d
}
class R19(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = other?.let { it.a == a } ?: false
    override fun hashCode(): Int { return arrayOf(a, b).contentHashCode() }
}
class R20(val a: Int, val b: Int, val c: Int) {
    override fun equals(other: Any?): Boolean { listOf(1).map { a -> 1 }; val (b, x) = other; return true }
    override fun hashCode() = c
}
class R21(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean { @a val x = 1; return true }
    override fun hashCode() = b
}
class R22(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int) {
    override fun equals(other: Any?): Boolean { other as a; b::class; c::foo; ::d; return true }
    override fun hashCode() = e
}
class R23(val it: Int, val b: Int) { override fun equals(other: Any?) = listOf(1).map { it } == other; override fun hashCode() = b }
class R24(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean { fun a() {}; class b; return true }
    override fun hashCode() = 1
}
class R25(val a: Int, val b: Int) { override fun equals(other: Any?) = other a 1; override fun hashCode() = b }
class R26(val a: Int, val b: Int) { override fun equals(other: Any?) = "$this" == "$a"; override fun hashCode() = b }
class R27(val a: Int, val b: Int) { override fun equals(other: Any?) = a == other
    override fun hashCode(): Int }
class R28(val a: Int, val b: Int) { override fun equals(other: Any?) = foo<a>() == other; override fun hashCode() = b }
class R29(val a: Int, val b: Int) { override fun equals(other: Any?) = a.a.a == other; override fun hashCode() = b; val a = 2 }
class R30(val a: Int) { val b = 1; val b = 2; override fun equals(other: Any?) = a == other; override fun hashCode() = b }
class R31(val a: Int, val b: Int) { override fun equals(other: Any?) = other == { x: a -> 1 }; override fun hashCode() = b }
class R32(val a: Int, val b: Int) {
    val Any?.ext get() = 1
    fun other() = a
    constructor() : this(1, 2)
    override fun equals(other: Any?) = ext == other
    override fun hashCode() = b
}
class R33(val a: Int, val b: Int) : Base(a) { override fun equals(other: Any?) = (a) == other; override fun hashCode() = (b) }
class R34(a: Int, b: Int) { val a = a; var b = b
    override fun equals(other: Any?): Boolean { return this.a == (other as R34).a }
    override fun hashCode(): Int { return b } }
class R35(val a: Int, val b: Int, val z: Int, val y: Int) { override fun equals(other: Any?) = z == a; override fun hashCode() = y + b }
class R36(val a10: Int, val a9: Int, val A: Int, val _a: Int, val a: Int, val z: Int) { override fun equals(other: Any?) = a10 + a9 + A + _a + a == 1; override fun hashCode() = z }
