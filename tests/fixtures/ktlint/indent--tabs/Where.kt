package indent.wheres

fun <T> a() where T : Any {
}

fun <T> b()
    where T : Any {
}

fun <T> c()
where T : Any {
}

fun <T, U> d()
    where T : Any,
          U : Any {
}

fun <T, U> e()
    where T : Any,
        U : Any {
}

fun <T, U> f() where T : Any,
                     U : Any {
}

fun <T, U> g() where T : Any,
    U : Any {
}

fun <T, U> h() where
    T : Any,
    U : Any {
}

fun <T, U> i()
    where
    T : Any,
    U : Any {
}

fun <T, U> j(): Int
    where T : Any,
          U : Any =
    1

fun <T, U> k(
    t: T,
): Int
    where T : Any,
          U : Any {
    return 1
}

fun <T, U> l(
    t: T,
): Int where T : Any,
             U : Any {
    return 1
}

fun <T, U> m(
    t: T,
) where T : Any,
        U : Any {
}

fun <T, U> n():
    Int
    where T : Any,
          U : Any {
    return 1
}

fun <T, U> o() // comment
    where T : Any,
          U : Any {
}

fun <T, U> p()
    // comment
    where T : Any,
          U : Any {
}

fun <T, U> q()
    where T : Any, // comment
          U : Any {
}

fun <T, U> r()
    where T : Any,
          // comment
          U : Any {
}

fun <T, U> s()
        where T : Any,
              U : Any {
}

fun <T, U> t()
  where T : Any,
        U : Any {
}

fun <T, U> u()
    where T : Map<
        String,
        Int,
    >,
          U : Any {
}

fun <T> v()
    where T : Any
    = 1

fun <T> w()
    where
        T : Any
{
}

class Outer {
    fun <T, U> a()
        where T : Any,
              U : Any {
    }

    fun <T, U> b() where T : Any,
                         U : Any {
    }

    fun <T, U> c() where T : Any,
        U : Any {
    }

    fun <T, U> d()
        where T : Any,
            U : Any {
    }

    fun <T, U> e(): Int
        where T : Any,
              U : Any =
        1

    val <T> T.f: Int
        where T : Any
        get() = 1

    val <T, U> T.g: Int
        where T : Any,
              U : Any
        get() = 1

    class Inner<T, U>
        where T : Any,
              U : Any

    class Inner2<T, U> where T : Any,
                             U : Any

    class Inner3<T, U>(
        val t: T,
    ) : B()
        where T : Any,
              U : Any

    interface Inner4<T, U> :
        B
        where T : Any,
              U : Any {
        fun f()
    }

    @Foo
    fun <T, U> annotated()
        where T : Any,
              U : Any {
    }

    private suspend fun <T, U> modifiers()
        where T : Any,
              U : Any {
    }
}

fun local() {
    fun <T, U> inner()
        where T : Any,
              U : Any {
    }
}

@Foo fun <T, U> annotatedSameLine()
    where T : Any,
          U : Any {
}

@Foo
fun <T, U> annotated()
    where T : Any,
          U : Any {
}

/** doc */ fun <T, U> documented()
    where T : Any,
          U : Any {
}

fun <T, U> ünïcödé() where T : Any,
                           U : Any {
}

fun <T, U> `😀`() where T : Any,
                        U : Any {
}

val <T, U> T.prop: Int
    where T : Any,
          U : Any
    get() = 1

val <T, U> T.prop2: Int where T : Any,
                              U : Any
    get() = 1
