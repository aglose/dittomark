package indent.params

fun good(
    a: Int,
    b: Int,
): Int = a + b

fun bad(
  a: Int,
        b: Int,
    ): Int = a + b

fun closing(
    a: Int
    ) {
}

fun closingFlat(
    a: Int
) {
}

fun firstOnLine(a: Int,
    b: Int) {
}

fun firstOnLineAligned(a: Int,
                       b: Int) {
}

fun defaults(
    a: Int =
        1,
    b: Int
    = 2,
    c: Int =
    3,
    d: List<Int> = listOf(
        1,
    ),
    e: () -> Unit = {
        println()
    },
    f: String = """
        raw
    """.trimIndent(),
) {
}

fun types(
    a:
        Int,
    b
    : Int,
    c:
    Int,
    d
        : Int,
    e: Map<
        String,
        Int,
    >,
    f: (
        Int,
    ) -> Unit,
    g: (
        Int
    ) -> (
        Int
    ) -> Unit,
    h: (
        (Int) -> Unit
    )?,
    i: (
        (Int) -> Unit
        )?,
    j: suspend (
        Int,
    ) -> Unit,
    k: Int.(
        Int,
    ) -> Unit,
    l: Map<String,
        Int>,
    m: kotlin.collections.Map<
        kotlin.String,
        kotlin.Int,
        >,
    n: kotlin
        .collections
        .List<Int>,
    o: List<
        List<
            Int
        >
    >,
) {
}

fun annotated(
    @Foo a: Int,
    @Foo
    b: Int,
    @Foo
        c: Int,
    @Foo @Bar
    d: Int,
    @Foo
    @Bar
    e: Int,
    @Foo(
        1,
    )
    f: Int,
    vararg g: Int,
    noinline
    h: () -> Unit,
    @Foo
    vararg i: Int,
    // comment
    j: Int,
    /* comment */ k: Int,
    /**
     * doc
     */
    l: Int,
) {
}

fun firstAnnotated(@Foo
    a: Int) {
}

fun firstAnnotated2(@Foo
                    a: Int,
                    b: Int) {
}

fun firstAnnotated3(@Foo a: Int,
    b: Int) {
}

fun firstAnnotated4(@Foo @Bar
    a: Int =
        1,
    b: Int) {
}

fun firstCommented(/* comment */
    a: Int) {
}

fun firstCommented2(// comment
    a: Int) {
}

fun firstModifier(vararg
    a: Int) {
}

fun firstPlain(a:
    Int,
    b: Int) {
}

class Ctor(@Foo
    val a: Int,
    val b: Int)

class Ctor2(
    @Foo
    val a: Int,
    private
    val b: Int,
    @Foo private val c: Int =
        1,
    @get:Foo
    @set:Foo
    var d: Int,
)

fun <T> typeParams() {
}

fun <
    T,
    U,
> typeParams2() {
}

fun <
    T,
    U,
    > typeParams3() {
}

fun <T,
    U> typeParams4() {
}

fun <T :
    Any> typeParams5() {
}

fun <
    T
    : Any,
> typeParams6() {
}

class Generic<
    T,
    U,
>

class Generic2<
    T,
    U,
    >

class Generic3<
    out T : Any,
    in U,
>(
    val t: T,
)

fun calls() {
    foo(
        1,
        2,
    )
    foo(
      1,
          2,
        )
    foo(1,
        2)
    foo(1,
      2
    )
    foo(
        1, 2,
        3,
    )
    foo(
        a = 1,
        b =
            2,
        c
        = 3,
        d =
        4,
    )
    foo(
        *args,
        *
        args,
    )
    foo(
        bar(
            1,
        ),
        bar(
        2,
        ),
        bar(
            baz(
                3,
            ),
        ),
    )
    foo(bar(
        1,
    ))
    foo(bar(baz(
        1,
    )))
    foo(1, bar(
        2,
    ), 3)
    foo(
        1 +
            2,
        a
            .b
            .c,
        if (a) {
            1
        } else {
            2
        },
        when (a) {
            1 -> 2
            else -> 3
        },
        object : Foo {
        },
        ::bar,
        Foo::class,
    )
    foo<
        Int,
        String,
    >()
    foo<
        Int,
        String,
        >()
    foo<Int,
        String>()
    foo<
        Map<
            Int,
            String,
        >,
    >(
        1,
    )
    foo(
        // comment
        1,
        /* comment */
        2,
        3, // trailing
        // last
    )
    foo(
        1
        ,
        2
    )
    foo(
    )
    foo(

    )
    foo
        (1)
    foo(
        1,
    )(
        2,
    )
    Foo(
        1,
    ).bar(
        2,
    )
    val x = Foo(
        1,
    )
    val y =
        Foo(
            1,
        )
    return foo(
        1,
    )
}

fun ctorCalls() {
    val a = listOf(
        listOf(
            1,
        ),
        listOf(
          2,
        ),
    )
    val b = mapOf(
        1 to
            2,
        3
            to 4,
        5 to listOf(
            6,
        ),
    )
    val c = foo(1)[
        0
    ]
    val d = foo[
        0,
        1,
    ]
    val e = foo[
        0,
        1,
        ]
    val f = foo[0,
        1]
}

fun contextual() {
    val f: context(A) () -> Unit = {
    }
    val g: (
        a: Int,
        b: Int,
    ) -> Unit = { a, b ->
    }
    val h: Foo<
        Int,
    > = foo()
    val i: Foo
        .Bar = foo()
    val j: Foo.
        Bar = foo()
    val k:
        Foo = foo()
    val l: Foo? = foo()
    val m: (
        Int
    )? = foo()
    val n: Foo &
        Any = foo()
    val o: Foo
        & Any = foo()
    val p: dynamic = foo()
}
