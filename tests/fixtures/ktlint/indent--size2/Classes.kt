package indent.classes

class A : B()

class A1 :
    B()

class A2 :
B()

class A3
    : B()

class A4
: B()

class A5 :
        B()

class A6 :
    B(),
    C,
    D

class A7 :
    B(),
      C,
  D

class A8 : B(),
    C,
    D

class A9 : B(),
C,
        D

class A10 :
    B(
        1,
    ),
    C {
    val x = 1
}

class A11 :
    B(
      1,
        ),
    C {
    val x = 1
    }

class A12 : B(
    1,
) {
    val x = 1
}

class A13(
    val a: Int,
) : B()

class A14(
    val a: Int,
) : B(),
    C

class A15(
    val a: Int,
) : B(),
C

class A16(
    val a: Int,
) :
    B(),
    C

class A17(
    val a: Int,
)
    : B(),
    C

class A18(
    val a: Int,
) : B(
        a,
    ),
    C

class A19(
    val a: Int,
) : B(
    a,
),
    C

class A20(val a: Int) : B(
    a,
), C

class A21(val a: Int) :
    B(
        a,
    ),
    C {
    fun f() {
    }
}

class A22(
    val a: Int,
) : B(), C {
    fun f() {
    }
}

class A23(
    val a: Int,
) : B(),
    C {
    fun f() {
    }
}

class A24(
    val a: Int,
) : B(),
    C,
    D {
    fun f() {
    }
}

class A25(
    val a: Int,
) : // comment
    B(),
    C

class A26(
    val a: Int,
) /* comment */ : B(),
    C

class A27(
    val a: Int,
) :
    // comment
    B(),
    C

class A28(
    val a: Int,
) : /* comment */ B(),
    C

class A29(
    val a: Int,
) : B(), // comment
    C

class A30 // comment
    : B()

class A31 : /* comment */
    B()

class A32
/* comment */
    : B()

class D1 : B by b

class D2 :
    B by b,
    C by
        c,
    D
    by d

class D3 : B by
    b

class D4 : B
    by b

class D5(
    b: B,
) : B by b,
    C by foo(
        {
            c
        },
    ),
    D by foo(
        1,
    )

class D6 : B by object : B {
    val x = 1
}

class D7 :
    B by
    b

class P1 constructor(val a: Int)

class P2
    constructor(val a: Int)

class P3
constructor(val a: Int)

class P4
    constructor(
        val a: Int,
    )

class P5
    constructor(
        val a: Int,
    ) : B()

class P6
    constructor(
        val a: Int,
    ) : B(),
        C

class P7
    constructor(
        val a: Int,
    ) : B(),
    C

class P8
    @Inject
    constructor(
        val a: Int,
    ) : B(),
        C {
        val x = 1
    }

class P9
    @Inject
    constructor(
        val a: Int,
    ) : B(),
        C {
    val x = 1
}

class P10
@Inject
constructor(
    val a: Int,
) : B(),
    C {
    val x = 1
}

class P11 @Inject constructor(
    val a: Int,
) : B(),
    C {
    val x = 1
}

class P12 private constructor(
    val a: Int,
) {
    val x = 1
}

class P13
    private
    constructor(
        val a: Int,
    ) :
        B() {
        val x = 1
    }

class P14 @Inject internal constructor(
    val a: Int,
) : B()

class P15
    // comment
    @Inject
    constructor(
        val a: Int,
    )

class P16 // comment
    @Inject
    constructor(val a: Int) :
        B()

class P17
    /* comment */
    constructor(val a: Int)

class P18<T>
    @Inject
    constructor(
        val a: T,
    ) : B()
    where T : Any

class S1 {
    constructor(a: Int) : this()

    constructor(a: Int, b: Int) :
        this()

    constructor(a: Int, b: Int, c: Int)
        : this()

    constructor(
        a: Int,
        b: Int,
        c: Int,
        d: Int,
    ) : this(
        a,
    )

    constructor(
        a: Int,
        b: Int,
        c: Int,
        d: Int,
        e: Int,
    ) : super(
            a,
        ) {
        println()
    }

    constructor(a: String) {
        println()
    }

    constructor(a: String, b: String) :
    this() {
        println()
    }

    @Foo
    constructor(a: Long) : this()

    @Foo constructor(a: Long, b: Long) :
        this()

    @Foo
    constructor(a: Long, b: Long, c: Long) :
        this()

    @Foo
    @Bar
    private constructor(a: Double) :
        this()

    @Foo
    private
    constructor(a: Double, b: Double) :
        this()

    // comment
    constructor(a: Float) :
        this()

    /**
     * doc
     */
    constructor(a: Float, b: Float) :
        this()

    private constructor(a: Char) :
        this()

    @Foo
        constructor(a: Char, b: Char) :
            this()

    @Foo constructor(a: Byte)

    @Foo
    constructor(a: Byte, b: Byte)

    @Foo
    constructor(a: Byte, b: Byte, c: Byte) {
        println()
    }
}

class W1<T> where T : Any

class W2<T>
    where T : Any

class W3<T>
where T : Any

class W4<T, U>
    where T : Any,
          U : Any

class W5<T, U>
    where T : Any,
        U : Any

class W6<T, U> where T : Any,
                     U : Any

class W7<T, U> where
    T : Any,
    U : Any

class W8<T, U>(
    val t: T,
) : B()
    where T : Any,
          U : Any {
    val x = 1
}

class W9<T, U> : B()
    where
        T : Any,
        U : Any

class W10<T, U> :
    B(),
    C
    where T : Any,
          U : Any

class W11<T, U> where T : Any,
    U : Any

class W12<T> // comment
    where T : Any

class W13<T>
    // comment
    where T : Any

interface I1 : A, B

interface I2 :
    A,
    B

interface I3<T> :
    A,
    B
    where T : Any

object O1 : B()

object O2 :
    B()

object O3 :
    B(),
    C {
    val x = 1
}

object O4
    : B()

object O5 : B(
    1,
), C

object O6 : // comment
    B()

object O7
    // comment
    : B()

class WithCompanion {
    companion object :
        B() {
        val x = 1
    }

    companion object Named :
        B(),
        C

    object Nested :
        B()
}

val obj = object :
    B() {
}

val obj2 = object : B(),
    C {
}

val obj3 =
    object :
        B(),
        C {
        val x = 1
    }

enum class E1 :
    I {
    A,
}

enum class E2(
    val a: Int,
) : I {
    A(
        1,
    ),
    B(2) {
        val x = 1
    },
}

annotation class Ann(
    val a: Int,
)

sealed interface Sealed :
    I

value class V(
    val a: Int,
) : I

data class Data(
    val a: Int,
    val b: Int,
) : I,
    J

class Inner {
    inner class X :
        B()

    class Y(
        val a: Int,
    ) : B(),
        C
}

fun local() {
    class L :
        B()

    class M(
        val a: Int,
    ) : B(),
        C
}
