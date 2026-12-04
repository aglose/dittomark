package app.pkg

/* @see Foo */
fun c1() {}
/* @param x the value */
fun c2() {}
/* @param x the value. */
fun c3() {}
/* @Deprecated */
fun c4() {}
/* @Composable @see x */
fun c5() {}
/*
 * Does something.
 * @return the result
 */
fun c6() {}
/*
 * Does something
 * @return the result
 */
fun c7() {}
/* See [Foo] for details */
fun c8() {}
/* See [the docs](https://example.com) */
fun c9() {}
/* handlers[0](event) */
fun c10() {}
/* map[key]?.let { it } */
fun c11() {}
/* x = a[i] (b) */
fun c12() {}
/* email me@example.com */
fun c13() {}
/*
 * Header
 * @Suppress("x")
 * @param y z
 */
fun c14() {}
/*
 * ```
 * @see inCode
 * ```
 * @see afterCode
 */
fun c15() {}
/* Use `foo[0](x)` here */
fun c16() {}
/* [a](
 * b) */
fun c17() {}
/* @property name the name */
class C18
/* @constructor creates
 * @see C19 */
class C19
/* @param[x] y */
fun c20() {}
/* `@see code` */
fun c21() {}
/* ``@see backticks */
fun c22() {}
/* x @see midline */
fun c23() {}
/* [a.b.C] and [x](y) */
fun c24() {}
/* @see a
 * @see b.c */
fun c25() {}
/*	@see tab */
fun c26() {}
/*
    @see indented
*/
fun c27() {}
/* é @see é */
fun c28() {}
/* Ünïcödé [lïnk](ürl) */
fun c29() {}
