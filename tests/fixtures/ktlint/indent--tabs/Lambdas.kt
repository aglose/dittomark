package indent.lambdas

fun lambdas(list: List<Int>, map: Map<Int, Int>) {
    list.forEach { println(it) }
    list.forEach {
        println(it)
    }
    list.forEach {
      println(it)
        }
    list.forEach { x ->
        println(x)
    }
    list.forEach { x ->
            println(x)
      }
    list.forEach {
        x ->
        println(x)
    }
    list.forEach {
            x ->
        println(x)
    }
    list.forEach {
            x ->
            println(x)
    }
    list.forEach { x
        ->
        println(x)
    }
    map.forEach { k,
                  v ->
        println(k + v)
    }
    map.forEach { k,
        v ->
        println(k + v)
    }
    map.forEach { k,
            v ->
        println(k + v)
    }
    map.forEach {
        k,
        v ->
        println(k + v)
    }
    map.forEach {
        k,
        v,
        ->
        println(k + v)
    }
    map.forEach {
            k,
            v ->
        println(k + v)
    }
    map.forEach {
            k,
            v
        ->
        println(k + v)
    }
    map.forEach { (k,
                      v) ->
        println(k + v)
    }
    map.forEach { (k, v) ->
        println(k + v)
    }
    map.forEach {
        (
            k,
            v,
        ),
        ->
        println(k + v)
    }
    map.forEach { k: Int,
                  v: Int ->
        println(k + v)
    }
    foo.bar.baz { aaaa,
                  bbbb ->
        println()
    }
    val someVeryLongName = foo.bar { aaaa,
                                     bbbb ->
        println()
    }
    val f = { a: Int,
        b: Int ->
        a + b
    }
    val g = { a: Int,
            b: Int ->
        a + b
    }
    val h = {
        a: Int,
        b: Int ->
        a + b
    }
    val i = {
            a: Int,
            b: Int ->
        a + b
    }
    val j: (Int) -> Int = {
        it
    }
    val k: (Int) -> Int =
        {
            it
        }
    val l = { ->
        1
    }
    val m = {
        ->
        1
    }
    val n = {}
    val o = {
    }
    val p = {
        // comment
    }
    val q = { // comment
        1
    }
    val r = {
        1
        // trailing
    }
    val s = { a: Int -> // comment
        a
    }
    val t = { a: Int ->
        // comment
        a
    }
    foo({
        1
    })
    foo(
        {
            1
        },
    )
    foo(1) {
        2
    }
    foo(
        1,
    ) {
        2
    }
    foo(1)
    {
        2
    }
    foo(1) { 2 }
    foo(1, {
        2
    }, 3)
    foo(1, { a ->
        2
    }, 3)
    foo(1, { a,
             b ->
        2
    }, 3)
    foo { a ->
        bar { b ->
            baz { c ->
                a + b + c
            }
        }
    }
    foo { a -> bar { b ->
        a + b
    } }
    foo {
        bar {
            baz {
                1
            }
        }
    }
    foo { bar {
        1
    } }
    foo label@{
        1
    }
    foo label@{ a ->
        1
    }
    list.map { it }.filter {
        it > 1
    }.forEach { x ->
        println(x)
    }
    list
        .map { x ->
            x
        }
        .forEach { x ->
            println(x)
        }
    list
        .map { x,
               y ->
            x
        }
    run {
        return@run
    }
    val x = run {
        1
    }
    val y =
        run {
            1
        }
    foo(fun(x: Int) {
        println(x)
    })
    foo(
        fun(x: Int) {
            println(x)
        }
    )
    foo(object : Runnable {
        override fun run() {
        }
    })
    val suspendLambda = suspend {
        1
    }
    val annotated = @Foo {
        1
    }
    val typed = fun Int.(a: Int): Int {
        return a
    }
    foo(a = {
        1
    }, b = {
        2
    })
    foo(
        a = {
            1
        },
        b = { x ->
            2
        },
    )
    val nested = { a: Int ->
        { b: Int ->
            a + b
        }
    }
    val multi = { a: Int,
                  b: Int ->
        a + b
    }
    foo.bar { a,
              b,
              c ->
        1
    }
    foo.bar { a,
               b ->
        1
    }
    foo.bar { a,
             b ->
        1
    }
    val unicode = "ünï".let { aaaa,
                              bbbb ->
        1
    }
    val unicode2 = "😀".let { aaaa,
                             bbbb ->
        1
    }
}

fun trailing(block: () -> Unit) = block()

val topLevel = { a: Int,
                 b: Int ->
    a + b
}

val topLevelCall = foo { a,
                         b ->
    a + b
}
