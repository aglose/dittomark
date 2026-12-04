package test.pkg

/* @see A1 */

class A1

/* @see A2 */
class A2(/* @see p1 */ val p1: Int, /* @see p2 */ p2: Int, /* @see p3 */ private val p3: Int) {
    /* @see m1 */
    fun m1() {
        /* @see local */
        fun local() {}
        /* @see lc */
        class LC
        /* @see lv */
        val lv = 1
    }
    /* @see pv */
    private fun pv() {}
    /* @see prop */
    val prop = 1
    /* @see acc */
    val acc: Int
        /* @see get */
        get() = 1
    /* @see sc */
    constructor() : this(1, 2, 3)
    /* @see co */
    companion object {
        /* @see cf */
        fun cf() {}
    }
    val anon = /* @see anon */ object {}
    /* @see ta */
    abstract class Abs
}

/* @see E */
enum class E {
    /* @see EA */
    EA,
    /* @see EB */
    EB { },
}
/* @see I */
interface I {
    /* @see ia */
    fun ia()
}
/* @see Ta */
typealias Ta = Int
val x = 1 /* @see trailing */
val y = 2
/* @see Obj */ object Obj
/** @see k */
/* @see afterDoc */
fun afterDoc() {}
/* @see beforeDoc */
/** doc */
fun beforeDoc() {}
// line
/* @see afterLine */
fun afterLine() {}
/* @see beforeLine */
// line
fun beforeLine() {}
@Suppress("x")
/* @see afterAnn */
fun afterAnn() {}
/* @see pc */
class PC /* @see pc2 */ constructor(val a: Int)
/* @see ext */
val String.ext: Int get() = 1
class Params(
    /* @see q1 */
    val q1: Int,
    /** doc */ /* @see q2 */ val q2: Int,
    /* @see q3 */ /** doc */ val q3: Int,
)
/* @see two1 */
/* plain */
fun two1() {}
/* plain */ /* @see two2 */
fun two2() {}
/* @see blank1 */

/* plain */
fun blank1() {}
val v = 1; /* @see afterSemi */ fun afterSemi() {}
class Body {
    /* @see firstMember */ fun firstMember() {}
}
fun call() {
    foo(/* @see objArg */ object : Runnable { override fun run() {} })
}
fun foo(r: Runnable) {}
/* (non-Javadoc) @see nonJavadoc */
fun nonJavadoc() {}
/**/
fun empty() {}
/* nested /* @see inner */ @see outer */
fun nested() {}
