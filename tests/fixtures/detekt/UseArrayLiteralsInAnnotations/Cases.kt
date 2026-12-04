@file:Suppress(names = arrayOf("unused"))
@file:JvmName("Cases")

package arrays

annotation class Test(val values: Array<String>)
annotation class Ints(val values: IntArray)
annotation class Longs(val values: LongArray)
annotation class Two(val a: Array<String>, val b: IntArray = intArrayOf(1))

@Test(arrayOf("value"))
fun test1() = Unit

@Ints(intArrayOf(1, 2))
fun test2() {}

@Longs(longArrayOf(1, 2))
fun test3() {}

annotation class Default(val s: Array<String> = arrayOf("a", "b"))

@Test(["value"])
fun test4() = Unit

annotation class AllDefaults(
    val a: BooleanArray = booleanArrayOf(true),
    val b: CharArray = charArrayOf('a'),
    val c: ByteArray = byteArrayOf(1),
    val d: ShortArray = shortArrayOf(1),
    val e: IntArray = intArrayOf(1),
    val f: LongArray = longArrayOf(1),
    val g: FloatArray = floatArrayOf(1f),
    val h: DoubleArray = doubleArrayOf(1.0),
    val i: UByteArray = ubyteArrayOf(1u),
    val j: UShortArray = ushortArrayOf(1u),
    val k: UIntArray = uintArrayOf(1u),
    val l: ULongArray = ulongArrayOf(1u),
    val m: Array<String> = arrayOf(),
    val n: Array<String> = emptyArray(),
    val o: Array<String> = [],
    val p: Array<String> = kotlin.arrayOf("a"),
    val q: Array<String> = (arrayOf("a")),
    val r: Array<String> = arrayOf<String>("a"),
    val s: Array<Int> = arrayOfNulls(1),
    val t: Array<String> = `arrayOf`("a"),
)

class NotAnAnnotation(val s: Array<String> = arrayOf("a", "b"))
data class NotAnAnnotationEither(val s: IntArray = intArrayOf(1))

@Two(a = arrayOf("x"), b = intArrayOf(1))
class Named

@Two(b = [1], a = arrayOf<String>("x"))
class Named2

@Two(*arrayOf("x"))
class Spread

@Test(kotlin.arrayOf("x"))
class Qualified

@Test((arrayOf("x")))
class Parenthesized

@Test(listOf("x").toTypedArray())
class OtherCall

@[Test(arrayOf("y")) Ints(intArrayOf(3))]
class Bracketed

class Targets(@param:Test(arrayOf("p")) val p: Int, @get:Ints(values = intArrayOf(1)) val q: Int) {
    @field:Test(arrayOf("f"))
    val field = 1

    @Test(arrayOf("m")) @Ints([1])
    fun method(@Test(arrayOf("a")) arg: Int) {
        @Test(arrayOf("local")) val local = 1
        val lambda = @Test(arrayOf("lambda")) { 1 }
        val typed: @Test(arrayOf("type")) Int = 1
    }
}

@Suppress("UseArrayLiteralsInAnnotations")
@Test(arrayOf("suppressed"))
class SuppressedCase

@Test(
    // a comment before the argument
    arrayOf("commented")
)
class Commented

annotation class Nested(val t: Test = Test(arrayOf("nested")), val u: Array<String> = arrayOf(arrayOf("x").first()))

@Nested(Test(arrayOf("inner")))
class NestedUse

annotation class Outer {
    annotation class Inner(val v: Array<String> = arrayOf("i"))
    class NotAnnotation(val v: Array<String> = arrayOf("i"))
}

@Test(values = arrayOf(*arrayOf("a")))
class Deep

annotation class Secondary(val v: IntArray = intArrayOf())
