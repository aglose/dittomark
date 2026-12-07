package redundanttype

typealias MyInt = Int

class Foo

object Bar

class Holder {
    val nonLocalInt: Int = 1 // non-local -> not reported!
}

val topLevelStr: String = "a" // non-local -> not reported!

fun test() {
    // Positive cases
    val b: Boolean = true
    val c: Char = 'a'
    val i: Int = 1
    val l: Long = 1L
    val f: Float = 1.0f
    val f2: Float = 1.0F
    val d: Double = 1.0
    val s: String = "hello"
    val s2: kotlin.String = "hello $i"
    val ki: kotlin.Int = 42
    val barRef: Bar = Bar // typeRef.text ("Bar") == "Bar" -> reported!
    val barAlias = Bar
    val barVarRef: Bar = barAlias // typeRef.text ("Bar") != "barAlias" -> NOT reported!
    val fooCall: Foo = Foo()

    // Negative cases
    val myInt: MyInt = 1 // typealias -> abbreviation != null -> NOT reported!
    val nullableInt: Int? = 1
    val longFromInt: Long = 1
    val doubleFromInt: Double = 1.0f.toDouble()
    val num: Number = 1
    val any: Any = "s"
    val qualifiedFoo: redundanttype.Foo = Foo() // text != "Foo"
    val fooWithArgs: List<Int> = listOf(1)

    println("$b $c $i $l $f $f2 $d $s $s2 $ki $barRef $barVarRef $fooCall")
    println("$myInt $nullableInt $longFromInt $doubleFromInt $num $any $qualifiedFoo $fooWithArgs")
}

@Suppress("RedundantExplicitType")
fun suppressed() {
    val x: Int = 1
    println(x)
}
