package cases

@Suppress("FunctionNaming")
fun MY_FUN() {}

@Suppress("FunctionName")
fun MY_FUN_ALIAS() {}

val f: (Int) -> Int = fun(i: Int): Int {
    return i + i
}

class WhateverTest {
    fun SHOULD_BE_FLAGGED_BY_DEFAULT() {}
}

class C : I {
    override fun shouldNotBeFlagged() {
        fun SHOULD_BE_FLAGGED() { }
    }
    override fun SHOULD_NOT_BE_FLAGGED() {}
}
interface I { fun shouldNotBeFlagged(); @Suppress("FunctionNaming") fun SHOULD_NOT_BE_FLAGGED() }

interface Foo
private class FooImpl : Foo

fun Foo(): Foo = FooImpl()

interface Gen<T>
fun <T> Gen(): Gen<T> = object : Gen<T> {}

fun `7his is a function name _`() = Unit

class Foo2 {
    fun `name with back ticks`() {
    }
}

class Bar {
    fun MYFun() {}
}

object Foo3 {
    fun MYFun() {}
}

fun `Hi bye`() = 3

data class D(val i: Int, val j: Int)
fun doStuff() {
    val (_, HOLY_GRAIL) = D(5, 4)
}

// Names.
fun a() {}
fun A() {}
fun aB1() {}
fun a_b() {}
fun _a() {}
fun `a`() {}
fun `ok`() {}
fun ünicode() {}
fun nameWithÜ() {}
fun x1() {}
fun `1x`() {}

// The factory exception compares the name as written with the simple name of the return type.
class Type
fun Type(): Type = TODO()
fun Other(): Type = TODO()
fun Type(x: Int): Type? = TODO()
fun Type(x: Long): cases.Type = TODO()
fun Type(x: Short): a.b.c.Type = TODO()
fun Type(x: Byte): Gen<Type> = TODO()
fun Gen(x: Byte): Gen<Type> = TODO()
fun Type(x: Char): @Suppress("x") Type = TODO()
fun Type(x: String): (Type) = TODO()
fun Type(x: Float): ((Type)) = TODO()
fun Type(x: Double): (Type)? = TODO()
fun Type(x: Any): () -> Type = TODO()
fun Type(x: Unit): Type.Nested = TODO()
fun Nested(x: Unit): Type.Nested = TODO()
fun Type(x: Nothing): `Type` = TODO()
fun `Type`(x: Boolean): Type = TODO()
fun `Type`(x: UInt): `Type` = TODO()
fun Type(x: List<Int>) = Type()
fun String.Type(): Type = TODO()
fun Type.Ext(): Type = TODO()
fun Type.Type(x: Int): Type = TODO()
fun <T : Type> T.Bound(): T = TODO()
fun <T> T(): T = TODO()
fun Dyn(): dynamic = TODO()
fun Type(x: Map<Int, Int>): Type & Any = TODO()
suspend fun Type(x: Set<Int>): suspend () -> Type = TODO()
fun Type(x: Array<Int>):
    Type = TODO()

// Where the finding is.
/** Documented. */
@Deprecated("x")
private inline fun <reified T> String.Extension_Bad(): T = TODO()
fun
NameOnTheNextLine() {}

// Everywhere a function can be.
fun outer() {
    fun Local_Bad() {}
    val o = object {
        fun In_Literal_Bad() {}
    }
    class Local {
        fun In_Local_Class_Bad() {}
    }
    val l = { fun In_Lambda_Bad() {} }
}
fun withDefault(x: () -> Unit = { fun In_Default_Bad() {} }) {}
val property = object : I {
    fun In_Property_Literal_Bad() {}
    override fun shouldNotBeFlagged() {}
    override fun SHOULD_NOT_BE_FLAGGED() {}
}
class Outer {
    class Nested { fun Nested_Bad() {} }
    companion object { fun Companion_Bad() {} }
    init { fun Init_Bad() {} }
    operator fun Operator_Bad() {}
    infix fun Infix_Bad(x: Int) {}
    abstract fun Abstract_Bad()
    external fun External_Bad()
}
enum class E {
    A { fun Entry_Bad() {} };
    fun Enum_Bad() {}
}
interface J {
    fun Interface_Bad()
}
