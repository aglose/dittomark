package p

class C {
    `foo` `bar`
    fun f() = 1
}

fun g(x: Int) {
    val y = x `in` 1
    val z = `a`.`b`?.`c`!!.`d`
}

class D(val a: Int, `b`)

fun h() = when (val `w` = 1) { `w` -> 1; else -> 2 }

@Suppress("UnnecessaryBackticks")
/** [`kd1`] */
fun suppressedAfterDoc() {}

/** [`kd2`] */
@Suppress("UnnecessaryBackticks")
fun suppressedBeforeDoc() {}

class E {
    /** [`kd3`] */
    @Suppress("UnnecessaryBackticks")
    val prop = 1

    fun m(/** [`kd4`] */ @Suppress("UnnecessaryBackticks") p: Int) {}

    fun n() {
        /** [`kd5`] */
        @Suppress("UnnecessaryBackticks")
        val local = 1
        /** [`kd6`] */
    }
}

@Suppress("UnnecessaryBackticks")
class F {
    /** [`kd7`] */
}

val q = 1 /** [`kd8`] */

fun `typeof`() {}
val `dynamic` = 1
val `value` = `typeof`()

class G {
    private `x`.`y`
    val v = 1 +
}

fun i() {
    val a = (1 `plus`)
    `foo`(1,, `bar`)
    if (`c` `d`) {}
}

fun j() = listOf(1).map { `it` -> `it` `x` }
