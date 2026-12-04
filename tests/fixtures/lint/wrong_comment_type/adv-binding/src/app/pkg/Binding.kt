package app.pkg

annotation class Ann

class Init {
    init {} /* @see afterInit */
    fun afterInit() {}
    val a: Int get() = 1 /* @see afterGetter */
    fun afterGetter() {}
}

enum class Ens {
    A, /* @see enumB */
    B,
    /* @see enumC */ C(),
    @Ann /* @see enumD */ D,
}

class Params(
    /* @see q4 */ /** doc */ @Ann val q4: Int,
    /** doc */ /* @see q5 */ @Ann val q5: Int,
    /** doc */ /* @see q6 */ protected val q6: Int,
    @Ann /* @see q7 */ val q7: Int,
    /* @see q8 */ @Ann val q8: Int,
    /* @see q9 */
    /** doc */
    @Ann
    val q9: Int,
)

annotation class Anno(/* @see annp */ val x: Int = 0)

@JvmInline
value class Vc(/* @see vcp */ val x: Int)

val lam = run {
    /* @see inLambda */ class InLambda
    InLambda()
}

val lam2 = run { /* @see inLambda2 */ class InLambda2
    InLambda2()
}

val obj = object {
    /* @see olf */
    fun olf() {}
    /* @see olp */
    val olp = 1
}

class Accessors {
    var p: Int = 0
        /* @see annGet */ @Ann get() = field
        @Ann /* @see annSet */ set(v) { field = v }
}

class Prev(val x: Int) /* @see trailClass */
fun afterClass() {}

fun one() {} ; /* @see afterSemi2 */
fun two() {}

/* @see first */ /* @see second */
fun twoOnLine() {}

/*
 * @Deprecated
 * @see later
 */
fun upperThenLower() {}

/*
 * Text here.
 * @property p the p
 */
class Section(val p: Int)

/*
 * 😀 @see emoji
 */
fun emojiMid() {}

/* 😀 x
 * @see emoji2 */
fun emoji2() {}

/* see [Foo](https://example.com) and 😀 */
fun link() {}

/* @see fn */ internal fun internalFun() {}

/* @see prot */
protected fun protectedTop() {}

/* @see op */
operator fun Int.invoke() {}

/* @see exp */
inline fun <reified T> inl() {}
