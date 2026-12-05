package cases

val a = foo(
    1,
)

val b =
    foo(
        1,
    )

val c = foo(1)

val d = listOf(1)
    .map { it }

val e = if (true) {
    1
} else {
    2
}

val f = when (x) {
    1 -> 2
    else -> 3
}

val g = try {
    1
} catch (e: Exception) {
    2
}

val h = object : Runnable {
    override fun run() {}
}

val i = x ?: run {
    1
}

val j = a +
    b

val k = 1 + foo(
    2,
)

fun l() = foo(
    1,
)

fun m(): Int = foo(
    1,
)

fun n(
    a: Int,
)
= foo(
    1,
)

fun o() {
    var x = 1
    x = foo(
        1,
    )
    x += foo(
        2,
    )
    bar(foo(
        1,
    ))
    bar(*arrayOf(
        1,
    ))
    bar(name = foo(
        1,
    ))
    listOf(1).map { foo(
        it,
    ) }
    listOf(1).map { a -> foo(
        a,
    ) }
    listOf(1).map { /* c */ foo(
        it,
    ) }
    when (x) {
        1 -> foo(
            1,
        )
        else -> if (true) {
            1
        } else {
            2
        }
    }
}

val p = """
    raw
""".trimIndent()

val q = "a" + """
    raw
"""

val r = x as
    Int

val s = !foo(
    1,
)

val t = arr[
    1,
]

val u = x is
    Int

val v = a?.b(
    1,
)

val w = /* comment */ foo(
    1,
)

val y = foo(
    /** doc */ 1,
)

val z = foo(1) +
    bar(
        2,
    )

val aa: Int
    get() = foo(
        1,
    )

class Cls(
    val p: Int = foo(
        1,
    ),
)
