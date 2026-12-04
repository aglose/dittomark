package app.pkg

import android.annotation.SuppressLint

/* @see s1 */
@Suppress("WrongCommentType")
fun s1() {}

/* @see s2 */

@Suppress("WrongCommentType")
fun s2() {}

/* @see s3 */ @SuppressLint("WrongCommentType") fun s3() {}

fun before() {} /* @see s4 */
@Suppress("WrongCommentType") fun s4() {}

class P(
    /** doc */ /* @see sp1 */ @Suppress("WrongCommentType") val sp1: Int,
    /* @see sp2 */ @Suppress("WrongCommentType") val sp2: Int,
    /* @see sp3 */ /** doc */ @Suppress("WrongCommentType") val sp3: Int,
    /* @see sp4 */ /** doc */ val sp4: Int,
)

class Q @Suppress("WrongCommentType") /* @see pc */ constructor(val x: Int)

class R /* @see pc2 */ @Suppress("WrongCommentType") constructor(val x: Int)

@Suppress("WrongCommentType")
class S {
    /* @see inner */

    fun inner() {}
}

val o = @Suppress("WrongCommentType") /* @see lit */ object {}

val o2 = /* @see lit2 */ @Suppress("WrongCommentType") object {}

var acc: Int = 0
    /* @see accS */
    @Suppress("WrongCommentType") get() = field

enum class E {
    /* @see eS */
    @Suppress("WrongCommentType") A,
}
