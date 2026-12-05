package indent.chains

fun chains(list: List<Int>, s: String?) {
    list
        .map { it }
        .filter { it > 1 }
    list
    .map { it }
            .filter { it > 1 }
    list.map { it }
        .filter { it > 1 }
        .forEach {
            println(it)
        }
    list.map { it }
      .forEach {
        println(it)
    }
    val a = list
        .map { it }
        .first()
    val b = list
            .map { it }
    .first()
    val c =
        list
            .map { it }
            .first()
    val d =
        list
        .map { it }
          .first()
    s
        ?.trim()
        ?.length
    s
    ?.trim()
            ?.length
    s?.trim()
        ?.length
        ?: 0
    s
        ?.trim()
        ?: ""
    val e = s
        ?: ""
    val f = s ?:
        ""
    val g = s
    ?: ""
    val h = s
        ?.trim()
            ?: ""
    val i = s?.let {
        it
    } ?: run {
        ""
    }
    val j = s
        ?.let {
            it
        }
        ?: run {
            ""
        }
    val k = s ?: s
        ?.trim()
        ?.trim()
    val l = s ?: s
        ?: s
        ?: ""
    val m = s
        ?: s?.trim()
            ?.trim()
    val n = s
        ?: list
            .map { it }
            .first()
    list.
        map { it }.
        first()
    foo.bar
        .baz
        .qux()
    foo.
    bar
    foo
        .bar.baz
        .qux
    foo.bar(
        1,
        2,
    ).baz(
        3,
    )
    foo.bar(
      1,
          2,
        ).baz(
    3,
    )
    foo
        .bar(
            1,
        )
        .baz {
            2
        }
    foo
        .bar(
        1,
        )
        .baz {
        2
        }
    this.foo
        .bar
    super.toString()
        .length
    Foo::class
        .java
    foo::
        bar
    foo
        ::bar
}

fun arrays(map: Map<String, List<Int>>, a: Array<IntArray>) {
    map["a"]
        ?.first()
    a[0][
        1
    ]
    a[
        0
    ][
        1
    ]
    a[
    0
        ]
    a[0]
        .size
    foo.bar[0](
        1,
    )
    foo.bar[0](
            1,
    )
    foo.bar[
        0
    ](
        1,
    )
    foo
        .bar[0](
            1,
        )
    foo.bar[0]
        .baz()
    foo
        .bar[0]
        .baz(
            1
        )
    foo.bar[0] {
        1
    }
    foo.bar[0](1) {
        2
    }
    foo?.bar[0](
        1,
    )
    bar[0](
        1,
    )
}

fun callChains() {
    foo()
        .bar()
        .baz()
    foo()()
        .bar()
    foo {
        1
    }.bar {
        2
    }
    foo {
        1
    }
        .bar {
            2
        }
    foo {
        1
    }
    .bar {
        2
    }
    foo(1)(
        2
    )(
        3
    )
    val x = foo(
        1,
    ).bar
        .baz
    val y = foo(
        1,
    )
        .bar
    val z = (
        foo
        ).bar
    val w = (
        foo
    ).bar
    val v = foo!!
        .bar!!
        .baz
    val u = foo++
        .bar
    val t = -foo
        .bar
    val r = !foo
        .bar
        .baz
    val q = foo as Bar
    val p = foo
        as Bar
    val o = foo as
        Bar
    val nn = foo
        as? Bar
        ?: return
    val ll = foo is
        Bar
    val kk = foo !is
    Bar
    val ii = foo in
        bar
}
