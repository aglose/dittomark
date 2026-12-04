package fixtures.parens

open class Base(val x: Int)

class A (val v: Int) : Base (1) {
    constructor (s: String) : this(1)

    constructor(d: Double) : this (1)

    val w get () = 1

    var z = 1
        set (value) {}
}

class P private constructor (val v: Int)

class Q : Base(1 ) {
    fun f () {}
}

enum class E(val n: Int) {
    A (1),
    B(2 ),
}

fun calls(x: Int) {
    foo (1)
    foo( 1)
    foo(1 )
    foo( 1 )
    foo()
    foo( )
    foo(
    )
    foo(
        1
    )
    foo(
        1)
    foo(1,
        2
    )
    foo(1, 2
    )
    foo(
        1,
        2,
    )
    foo( /* c */ 1)
    foo(/* c */ 1)
    foo(1 /* c */ )
    foo( // c
        1
    )
    foo(
        // c
        1
    )
    if ( x > 1) {}
    if (x > 1 ) {}
    if (x > 1) {}
    if
    (x > 1) {}
    while ( true) {}
    when ( x) {}
    for (i in 1..2 ) {}
    val p = ( 1 + 2)
    val q = (1 + 2 )
    val r = (
        1 + 2
    )
    val s = (
        1 + 2)
    val t = (1 +
        2
    )
    val u = (1 + 2
    )
    try {} catch ( e: Exception) {}
    try {} catch (e: Exception ) {}
    try {} catch (e: Exception) {}
    val l = { ( a, b): Pair<Int, Int> -> a }
    val m = listOf(1).map { it } .filter ( { it > 0 } )
    bar(fun (y: Int) = y)
    bar(fun(y: Int) = y)
    this.foo (1)
    super.toString ()
}

fun foo(vararg x: Int) {}

fun bar(f: (Int) -> Int) {}

val ft: suspend (Int) -> Unit = {}
val ft2: ( Int) -> Unit = {}
val ft3: (Int ) -> Unit = {}
val nt: ( String)? = null

annotation class Ann(val s: String)

@Ann ("x")
fun annotated() {}

@Ann( "x")
fun annotated2() {}

class S : Base {
    constructor() : super (1)

    constructor(i: Int) : super( i)
}

fun `backtick name` () {}

fun twoLines(
    a: Int, b: Int) {}

fun threeLines(
    a: Int,
    b: Int) {}

fun tight(a: Int,
    b: Int
) {}

class CommentAfter constructor /* after */ (val foo: Int)

class CommentAfterTight constructor /* after */(val foo: Int)

fun catchDoc() {
    try {
    } catch (
        /** doc */
        e: Exception) {
    }
    try {
    } catch (
        // c
        e: Exception) {
    }
}

fun paramDoc(
    /** doc */
    a: Int) {}

fun paramComment(
    // c
    a: Int) {}
