package indent.whens

fun whens(x: Int, s: Any?) {
    when (x) {
        1 -> println()
        2 -> {
            println()
        }
        3 ->
            println()
        4,
        5 -> println()
        6,
        7 ->
            println()
        else -> println()
    }
    when (x) {
      1 -> println()
            2 -> {
            println()
              }
        3 ->
        println()
        4,
            5 -> println()
        else ->
                println()
    }
    when (x) {
        1
        -> println()
        2
            -> println()
        3
        -> {
            println()
        }
        4
        ->
            println()
        5,
        6
        -> println()
        7 // comment
        -> println()
        8 /* comment */
        -> {
            println()
        }
        9
        // comment
        -> println()
        else
        -> println()
    }
    when (
        x
    ) {
        1 -> println()
    }
    when (
    x
        ) {
        1 -> println()
    }
    when (val y =
        x
    ) {
        1 -> println()
    }
    when (
        val y = x
    ) {
        1 -> println()
    }
    when (x)
    {
        1 -> println()
    }
    when
    (x) {
        1 -> println()
    }
    when {
        x == 1 -> println()
        x == 2 &&
            x == 3 -> println()
        x == 4 ||
        x == 5 -> println()
        x in 1..2 -> println()
        else -> {
        }
    }
    when (s) {
        is String -> println()
        is Int,
        is Long -> println()
        !is
        Any -> println()
        in
        list -> println()
        null -> println()
        else -> println()
    }
    val v = when (x) {
        1 -> "a"
        2 ->
            "b"
        else -> "c"
    }
    val w =
        when (x) {
            1 -> "a"
            else -> "c"
        }
    val u = when (x) {
        1 -> foo(
            1,
        )
        2 -> foo
            .bar
            .baz
        3 -> if (true) {
            1
        } else {
            2
        }
        4 -> if (true)
            1
        else
            2
        5 -> a +
            b
        6 -> {
            1
        }
        7 -> when (x) {
            1 -> 2
            else -> 3
        }
        8 -> """
            raw
        """.trimIndent()
        9 -> try {
            1
        } catch (e: Exception) {
            2
        }
        10 -> x
            ?: 1
        11 -> { a ->
            a
        }
        else -> 0
    }
    when (x) {
        // comment
        1 -> println()
        /* comment */
        2 -> println()
        /**
         * doc
         */
        3 -> println()
        4 -> println() // trailing
        5 ->
            // comment
            println()
        6 -> // comment
            println()
        7 -> {
            // comment
        }
      // misplaced
        else -> println()
        // last
    }
    when (x) {
        1 -> println(); 2 -> println()
        3 -> println();
        else -> println()
    }
    when (x) {
        1,
        -> println()
        2,
        3,
        -> {
            println()
        }
    }
    when (x) { 1 -> println()
        2 -> println() }
    when (x) {
        foo(
            1
        ) -> println()
        foo
            .bar -> println()
        a +
            b -> println()
    }
}

fun guards(x: Any) {
    when (x) {
        is String if x.isEmpty() -> println()
        is Int
            if x > 1 -> println()
        else -> println()
    }
}
