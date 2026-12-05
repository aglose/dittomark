// eol one
// eol two

/* block one */
/* block two */

/* block three */

/* block four */

/** kdoc one */
/** kdoc two */
fun a() {}

/** kdoc three */

/** kdoc four */
fun b() {}

/** kdoc */
// eol after kdoc
fun c() {}

/** kdoc */

// eol after kdoc and a blank line
fun d() {}

/** kdoc */
/* block after kdoc */
fun e() {}

// eol
/* block after eol */
fun f1() {}

// eol

/* block after eol and a blank line */
fun f2() {}

/* block */
// eol after block
fun g1() {}

/* block */

// eol after block and a blank line
fun g2() {}

// eol
/** kdoc after eol */
fun h1() {}

// eol

/** kdoc after eol and a blank line */
fun h2() {}

/* block */
/** kdoc after block */
fun i1() {}

/* block */


/** kdoc after block and two blank lines */
fun i2() {}

fun j(a: Int) {
    val x = 1 /* a */ /* b */
    val y = 2 /* a */ // b
    val z = 3 // a
    // b
    // c
    foo(/* a */ /* b */ /** c */ // d
        a)
    foo(/** a */ /** b */)
    foo(/** a */ // b
        a)
    foo(/* a */// b
        a)
    foo(/* a *//* b */ a)
}

/**
 * Doc.
 */
// eol after multiline kdoc
class K {
    // eol
    /* block */
    val a = 1
}
