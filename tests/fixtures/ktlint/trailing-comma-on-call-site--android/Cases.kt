package fixture

annotation class Ann(val values: IntArray)

open class Base(a: Int, b: Int)

class Sub :
    Base(
        1,
        2
    )

enum class Color(val v: Int) {
    RED(
        1
    ),
    GREEN(2),
}

@Ann([1, 2,])
fun single() {
    foo(1, 2,)
    foo(1, 2)
    foo()
    foo(
    )
    foo(1, /* c */)
    val m = mapOf<String, Int,>()
    val x = arr[1, 2,]
}

@Ann(
    [
        1,
        2
    ]
)
fun multi() {
    foo(
        1,
        2
    )
    foo(
        1,
        2,
    )
    foo(
        1, 2)
    foo(1,
        2)
    foo(1, 2
    )
    foo(
        1
    ) { it }
    foo(1, {
        it
    })
    foo(1, 2 // comment
    )
    foo(1, 2, // comment
    )
    foo(1, 2 /* block
    */)
    foo(a = 1,
        b = 2)
    val m = mapOf<
        String,
        Int
        >()
    val n: Map<
        String,
        Int,
        > = emptyMap()
    val x = arr[
        1,
        2
    ]
    val y = arr[1, foo(
        2
    )]
    val z = foo<String>("a"
    )
}

@Ann([
])
fun emptyLiteral() {
    foo(
        *arr
    )
    bar(
        a = 1
    )
}
