package indent.misc

fun String
    .receiverOnTwoLines() = 1

fun <T> List<T>.
    receiverDot() = 1

fun <T> List<T>
        .receiverDeep() = 1

fun Map<
    String,
    Int,
>.receiverTypeArguments() = 1

fun (
    () -> Unit
).receiverParenthesized() = 1

fun (
    () -> Unit
    ).receiverParenthesized2() = 1

inline
fun <reified T> modifiersOnOwnLine() = 1

public
    inline
        fun modifiersStepped() = 1

fun interface Sam {
    fun call()
  fun other() = 1
}

fun `backticked name`(
    `a b`: Int,
  `c d`: Int,
) = 1

fun functionTypes(): (
    Int,
) -> (
    Int
) -> Unit = {
    {
    }
}

fun functionTypes2():
    (Int) -> Unit = {
    }

fun returnsLambda() = { a: Int ->
    a
}

fun returnsLambda2() =
    { a: Int ->
        a
    }

fun returnsObject() = object : Any() {
    val a = 1
}

fun returnsIf(a: Boolean) = if (a) {
    1
} else {
    2
}

fun returnsWhen(a: Int) = when (a) {
    1 -> 2
    else -> 3
}

fun returnsTry() = try {
    1
} catch (e: Exception) {
    2
}

fun returnsCall() = foo(
    1,
)

fun returnsChain() = foo
    .bar()
    .baz()

fun returnsBinary() = 1 +
    2

fun returnsElvis(a: Int?) = a
    ?: 1

fun returnsString() = "a" +
    "b"

fun <T> generic(
    t: T,
): List<
    T,
> = listOf(
    t,
)

fun superCalls() {
    super<Foo>
        .bar()
    super
        .baz()
    this@Outer
        .qux()
}

fun mixed(list: List<Int>, flag: Boolean) {
    val result = list
        .filter {
            if (flag) {
                it > 1
            } else {
                when (it) {
                    1 -> true
                    else ->
                        false
                }
            }
        }
        .map { value ->
            foo(
                value,
                bar = {
                    value + 1
                },
            ) ?: run {
                0
            }
        }
        .fold(0) { acc,
                   value ->
            acc + value
        }
    val result2 = list
      .filter {
          if (flag) {
            it > 1
            } else {
              when (it) {
                  1 -> true
                    else ->
                      false
              }
          }
      }
          .map { value ->
            foo(
              value,
                  bar = {
                value + 1
                    },
            ) ?: run {
            0
          }
      }
    if (flag) list.forEach {
        println(it)
    } else list.forEach { x ->
        println(x)
    }
    if (flag &&
        list.any {
            it > 1
        } &&
        list.all { x ->
            x > 1
        }
    ) {
        println()
    }
    val pair = foo(
        1,
    ) to foo(
        2,
    )
    val pair2 = 1 to
        2 to
        3
    val range = 1..foo(
        2,
    )
    val index = list[
        foo(
            1,
        ),
    ]
    val cast = foo(
        1,
    ) as Int
    val check = foo(
        1,
    ) is Int
    val neg = -foo(
        1,
    )
    val notNull = foo(
        1,
    )!!
    val inc = foo[
        1
    ]++
    val callable = ::foo
    val callable2 = Foo::
        bar
    val callable3 = foo(
        1,
    )::bar
    val klass = foo(
        1,
    )::class
    list.forEach { println(it) }; list.forEach {
        println(it)
    }
}

fun stringsInCalls() {
    foo(
        "a" +
            "b",
        "c ${
            1
        }",
        """
        d
        """.trimIndent(),
    )
    foo("a ${foo(
        1,
    )} b")
    foo("a ${if (true) {
        1
    } else {
        2
    }} b")
    val s = "a ${foo {
        1
    }} b"
    val t = "${a}${
        b
    }${c}"
    val u = "a $b ${
        c
            .d
    }"
}

class Outer {
    inner class Inner {
        fun f() {
            this@Outer
                .toString()
        }
    }

    val lazyValue: String by lazy(
        LazyThreadSafetyMode.NONE,
    ) {
        "a"
    }

    val observable by Delegates.observable(
        1,
    ) { _, _, _ ->
    }

    operator fun get(
        a: Int,
        b: Int,
    ) = a + b

    infix fun to(
        other: Outer,
    ) = this

    tailrec fun loop(n: Int): Int =
        if (n == 0) {
            0
        } else {
            loop(n - 1)
        }

    suspend fun susp() =
        withContext(Dispatchers.IO) {
            1
        }

    external fun ext()

    abstract fun abs(
        a: Int,
    ): Int
}

val topLevelLambda: (Int) -> Int = { a ->
    a
}

val topLevelObject = object {
    val a = 1
  val b = 2
}

val topLevelIf = if (true)
    1
else
    2

val topLevelWhen = when {
    true -> 1
  else -> 2
}

val topLevelChain = listOf(1)
    .map { it }
  .first()

val topLevelCall = foo(
    1,
  2,
      3,
)

  val shifted = 1
