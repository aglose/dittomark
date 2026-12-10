package test.pkg

class A {
    init {
        sessionObserver.addListener(
            object : SessionListener {
                override fun onSessionDeleted(userId: String) {
                    clear()
                }
            },
        )
        foo(
            1,
            object : L {
                override fun a() = 1
            },
            2,
        )
        foo(
            bar {
                1
            },
        )
        foo(
            a =
                bar {
                    1
                },
            b = 2,
        )
        val x =
            foo {
                1
            } + 2
        val y =
            baz(
                if (a) {
                    1
                } else {
                    2
                },
            ).qux()
        foo(
            listOf(
                1,
                2,
            ),
        )
        foo(
            """
            a
            """.trimIndent(),
        )
    }
}
