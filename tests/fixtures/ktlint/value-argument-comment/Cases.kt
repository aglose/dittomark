fun foo(vararg a: Any?, b: Any? = null) {}

fun f(x: Int, list: List<Int>) {
    foo(1 /* after */)
    foo(/* before */ 1)
    foo(1, /* between */ 2)
    foo(1 // eol
    )
    foo(
        1, // eol after comma
        2,
    )
    foo(
        // on its own line
        1,
    )
    foo(b = /* in named */ 1)
    foo(b /* before eq */ = 1)
    foo(b = // eol in named
        1)
    foo(
        b =
            // own line in named
            1,
    )
    foo(*/* spread */ list.toTypedArray())
    foo(* /* spread */ list.toTypedArray())
    foo(x /* binary */ + 1)
    foo(x + /* binary */ 1)
    foo(bar(/* inner call */ 1))
    foo(bar(1 /* inner call */))
    foo({ /* lambda */ x })
    foo(/** doc */ 1)
    foo(b = /** doc */ 1)
    foo(
        /** doc on own line */
        b = 1,
    )
    foo(if (x > 1) /* c */ 1 else 2)
    foo("a" /* str */)
    foo(x.let { /* in lambda */ it })
    foo(1) { /* trailing lambda */ }
    foo(x) /* after call */
    foo(
        b = 1 // trailing
    )
    foo(
        b // before eq on next line
            = 1,
    )
    foo(
        1 /* a */ /* b */,
    )
}

class C(val a: Int = /* default */ 1)

annotation class Ann(val v: Int)

@Ann(/* in annotation */ 1)
fun g() {}

@Ann(v = /* in annotation named */ 1)
fun h() {}

class D : Base(/* super call */ 1)

open class Base(val a: Int)
