package cases

class A1(val a: Int)

class A2(
    val a: Int,
)

class A3( val a: Int , val b: Int )

class A4(val a: Int,  val b: Int)

class A5(@Ann val a: Int)

class A6(
    val a: Int, // comment
    val b: Int,
)

class A7()

class A8 constructor()

expect class A9()

class A10() {
    constructor(a: Int) : this()
}

class A11() {
    constructor(a: Int)
}

class A12(/* c */)

class A13(val a: Int) : B()

class A14(val a: Int) :
    B()

class A15(val a: Int) : B(), C, D by d

class A16(
    val a: Int,
) : B(),
    C

class A17(
    val a: Int,
) :
    B(),
    C

class A18 : C, B()

class A19 : B ()

class A20{
}

class A21(val a: Int)
{
}

class A22(val someVeryLongParameterName: Int, val anotherVeryLongParameterName: String, val yetAnother: Long) : B()

class A23(val a: Int, val b: String = """
    raw
""")

/** doc */
@Ann
data class A24(
    /** param doc */
    val a: Int,
    val b: Int,
)

class A25(val a: Int) : SomeVeryLongSuperTypeName(), AnotherVeryLongSuperTypeName, YetAnotherVeryLongSuperTypeName

class A26 @Inject constructor(val a: Int)

interface A27 : B, C

enum class A28(val a: Int) { X(1), Y(2) }

class A29 : B() // trailing

class A30(
    val a: Int
) : B(),
    C

class A31(val a: Int) : // comment
    B()

object A32 : B()

class A33<T : Any>(val t: T) where T : Comparable<T>
