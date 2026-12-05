package cases

/* ktlint-disable no-semi */
fun a() {
    val x = 1;
}
/* ktlint-enable no-semi */

fun b() {
    val y = 2; // ktlint-disable no-semi
    val z = 3; // ktlint-disable
}

// @formatter:off
fun c() {
    val q = 1;
}
// @formatter:on

fun d() {
    val r = 1;
    /* @formatter:off no-semi */
    val s = 1;
    /* @formatter:on no-semi */
    val t = 1;
    // @formatter:off
    val u = 1;
}

fun e() {
    val v = 1;
}

class K {
    // @formatter:off
    val w = 1;
    fun g() {
        val i = 1;
    }
}

val after = 1;
// @formatter:off
val last = 1;
val last2 = 1;
