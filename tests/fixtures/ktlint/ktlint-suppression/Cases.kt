@file:Suppress("ktlint:standard:no-semi", "ktlint:no-wildcard-imports", "ktlint:standard:not-a-rule")

package cases

import foo.* // ktlint-disable no-wildcard-imports

@Suppress("ktlint:experimental:no-semi", "ktlint", "ktlint:filename")
class A {
    @SuppressWarnings("ktlint:standard:max-line-length", "ktlint:bogus-rule")
    fun f() {
        val x = 1 // ktlint-disable
        val y = 2 // ktlint-disable no-semi unknown-rule standard:other-rule
        // ktlint-disable no-semi
        val z = 3
        // ktlint-enable no-semi
    }

    /* ktlint-disable no-semi */
    fun g() {
        val a = 1;
    }
    /* ktlint-enable no-semi */

    fun h() {
        /* ktlint-disable max-line-length */
        val a = 1
        /* ktlint-enable max-line-length */
        /* ktlint-disable no-semi */
        val b = 2
        /*ktlint-disable*/
    }
}

/* ktlint-disable */
fun top() {}

@Deprecated("ktlint:standard:nonsense")
fun deprecated() {}

val s = "ktlint:standard:in-a-string"

fun call() = foo(@Suppress("ktlint:no-semi") 1)

fun lists(
    /* ktlint-disable no-semi */
    a: Int,
    b: Int,
    /* ktlint-enable no-semi */
) {}

// ktlint-disable-all
/* ktlint-enable foo */
