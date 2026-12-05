/* file start */ package a

/* alone */
/* then code */ val a = 1
val b = 1 /* trailing single */
val c = 2 /* trailing
    multi */
val d = /* between */ 3
val e = /* between
    multi */ 4
val f = /* between multi
    */
    5
val g = 6 /* a */ /* b */
/* a */ /* b */ val h = 7
/* multi
   line */ val i = 8
/* multi
   line */
val j = 9

class C {
    /* first */ val x = 1
    val y = 2 /* second */

    fun g() { /* empty */ }
    fun h() {/* tight */}
    fun i() { /* open */
    }
    fun j() { /* a */ /* b */ }
    fun k() {
        foo(/* arg */)
        foo(/* arg */ 1)
        foo(1, /* arg */)
        foo(
            /* arg */
            1,
        )
        foo(
            1, /* arg */
            2,
        )
        foo(
            1,
            /* arg */ 2,
        )
        foo(
            1, /* multi
            line */
        )
        val z = if (a) /* x */ b else c
        val y = a +/* x */ b
        val w = a /* x */
            + b
        return /* r */
    }
}

fun m() { /* multi
   line */ }
fun n() { /* a */ x() }
fun o() {
    x() /* a */ }
fun p() { x() /* a */
}
/* last */
   /* indented last */