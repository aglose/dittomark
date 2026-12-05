@file:Foo(
    1,
)
@file:[
    Foo
    Bar
]

package indent.annotations

@Foo
class A

@Foo
    class A1

  @Foo
class A2

@Foo(
    1,
)
class A3

@Foo(
  1,
    )
class A4

@Foo(
    [
        1,
        2,
    ],
)
class A5

@Foo([
    1,
    2,
])
class A6

@Foo(
    a = [
        1,
    ],
    b = [
      2,
        ],
)
class A7

@[
    Foo
    Bar
]
class A8

@[Foo
    Bar]
class A9

@Foo @Bar
class A10

@Foo
@Bar
    @Baz
class A11

@Foo(
    bar = Bar(
        1,
    ),
    baz = arrayOf(
        Baz(
            1,
        ),
    ),
)
class A12

class Members {
    @Foo
    val a = 1

    @Foo
        val b = 1

    @Foo val c =
        1

    @Foo
    @Bar
    fun f() {
    }

    @Foo
    fun g() =
        1

    @Foo(
        1,
    )
    fun h(
        @Foo
        a: Int,
    ) {
    }

    @get:Foo
    val d: Int
        get() = 1

    @field:[
        Foo
        Bar
    ]
    val e = 1

    @Foo fun i() {
    }

    @Foo private
    fun j() {
    }

    private
    fun k() {
    }

    private
        fun l() {
        }

    public
    final
    override
    fun m() {
    }

    @Foo
    private val n: Int by lazy {
        1
    }

    @Foo
    lateinit
    var o: String
}

fun annotatedExpressions(a: Int) {
    @Foo
    val x = 1
    @Foo
        val y = 1
    @Foo
    println()
    @Foo
        println()
    val z = @Foo
        1
    val w = @Foo
    1
    val v =
        @Foo
        1
    val u =
        @Foo
            1
    @Suppress("x")
    when (a) {
        1 -> println()
    }
    @Foo
    if (a == 1) {
        println()
    }
    @Foo
    foo
        .bar()
    foo(
        @Foo
        1,
        @Foo
            2,
        @Foo 3,
    )
    @Foo
    @Bar
    println()
    @Foo run {
        println()
    }
    val l = @Foo {
        println()
    }
    val m = @Foo
    {
        println()
    }
    val n = @Foo fun() {
        println()
    }
    @Foo(
        1,
    )
    println()
    @Foo label@
    println()
    val o = label@
        1
}

fun types(
    a: @Foo Int,
    b: @Foo
    Int,
    c: @Foo
        Int,
    d: List<
        @Foo
        Int,
    >,
    e: @Foo(
        1,
    ) Int,
) {
}

context(Foo)
fun contextReceiver() {
}

context(
    Foo,
    Bar,
)
fun contextReceivers() {
}

context(
    Foo,
    Bar,
    )
fun contextReceivers2() {
}

context(
  Foo,
        Bar
)
fun contextReceivers3() {
}

context(Foo,
    Bar)
class ContextClass

context(foo: Foo)
fun contextParameter() {
}

context(
    foo: Foo,
    bar: Bar,
)
fun contextParameters() {
}

context(
    foo: Foo,
    bar: Bar,
)
val contextProperty: Int
    get() = 1

fun collectionLiterals() {
    val a = [
        1,
        2,
    ]
    val b = [
        1,
        2,
        ]
    val c = [1,
        2]
    val d = [
        [
            1,
        ],
    ]
}

@Target(
    AnnotationTarget.CLASS,
    AnnotationTarget.FUNCTION,
)
@Retention(AnnotationRetention.SOURCE)
annotation class Foo(
    val a: Array<String> = [
        "a",
    ],
)

enum class E {
    @Foo
    A,

    @Foo
        B,

    @Foo(
        1,
    )
    C,
}
