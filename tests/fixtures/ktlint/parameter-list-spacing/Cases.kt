package fixtures.paramlist

annotation class Ann

fun ok(a: Int, b: String) = 1

fun empty( ) = 1

fun emptyNewline(
) = 1

fun leading( a: Int) = 1

fun trailing(a: Int ) = 1

fun beforeComma(a: Int , b: Int) = 1

fun beforeCommaNewline(
    a: Int
    , b: Int
) = 1

fun afterCommaMissing(a: Int,b: Int) = 1

fun afterCommaTwo(a: Int,  b: Int) = 1

fun afterCommaNewline(
    a: Int,
    b: Int,
) = 1

fun trailingComma(a: Int, b: Int, ) = 1

fun colonBefore(a : Int) = 1

fun colonMissing(a:Int) = 1

fun colonTwo(a:  Int) = 1

fun colonNewline(
    a:
        Int,
) = 1

fun modifiers(vararg  a: Int) = 1

fun annotated(@Ann  a: Int) = 1

fun annotatedNewline(
    @Ann
    a: Int,
) = 1

fun annotatedTwo(@Ann  @Ann b: Int) = 1

fun annotatedNewlineBetween(
    @Ann
    @Ann b: Int,
) = 1

fun modifierNewline(
    vararg
    a: Int,
) = 1

fun withDefault(a: Int  = 1, b: Int =2) = 1

fun comment(/* c */ a: Int) = 1

fun commentTrailing(a: Int /* c */) = 1

fun commentBetween(a: Int, /* c */  b: Int) = 1

fun commentMiddle(a: Int /* c */ , b: Int) = 1

fun commentAfterColon(a: /* c */ Int) = 1

fun commentAfterColonTight(a:/* c */Int) = 1

fun eolComment(
    a: Int, // c
    b: Int,
) = 1

fun functionTypes(f: (Int , String) -> Unit, g: ( Int) -> Unit, h: (Int,String) -> Unit) = 1

fun suspendType(f:  suspend () -> Unit) = 1

fun suspendTypeNewline(
    f:
        suspend () -> Unit,
) = 1

class C(val a: Int , private  val b: Int, var c:Int) {
    constructor( x: String) : this(1, 2, 3)

    var p = 1
        set( value) {}
}

val lambda = { a: Int ,b: Int -> a + b }
val lambda2 = { a:Int -> a }
val lambda3 = { (a, b): Pair<Int, Int> -> a + b }
val lambda4 = { a: Int,  b: Int -> a + b }

fun catches() {
    try {
    } catch (e : Exception) {
    }
    for (i : Int in 1..2) {}
}

fun kdoc(
    /** doc */
    a: Int,
) = 1

fun kdocSpaced(a: Int,  /** doc */  b: Int) = 1

fun kdocTight(a: Int,/** doc */ b: Int) = 1

fun onlyComment( /* c */ ) = 1

fun commentThenSpaces(a: Int /* c */  , b: Int) = 1

fun eolTrailing(
    a: Int , // c
    b: Int
    , // d
) = 1

fun blockTrailing(
    a: Int /* c */ ,
    b: Int, /* d */  c: Int,
) = 1

val lambdaComment = { a: Int, /* c */  b: Int -> a + b }
val lambdaTrailing = { a: Int /* c */ , b: Int -> a + b }

class D(
    /** doc */  val a: Int,
    val b: Int , /* c */
)
