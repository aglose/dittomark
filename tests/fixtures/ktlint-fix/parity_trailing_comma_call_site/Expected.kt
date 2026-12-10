package test.pkg

val a =
    foo(
        1,
        2,
    )

val b = foo(1, 2)

val c =
    listOf<
        Int,
    >(
        1,
    )

val d = mapOf<String, Int>()

val e =
    arr[
        1,
        2,
    ]

val f = arr[1, 2]

@Ann(
    [
        1,
        2,
    ],
)
val g = 1

@Ann([1, 2])
val h = 1

val i =
    foo(
        1,
        2, // c
    )

val j =
    foo(
        1,
        bar(
            2,
        ) { it },
    )

val k =
    foo(1) {
        it
    }

val l =
    foo(
        1,
        2,
    )

val m: Map<
    String,
    Int,
> = emptyMap()

val n =
    foo(
        1,
        2,
    )

val o =
    foo(
        1,
        2,
    )

val p =
    foo(
        a = 1,
        b =
            listOf(
                2,
                3,
            ),
    )
