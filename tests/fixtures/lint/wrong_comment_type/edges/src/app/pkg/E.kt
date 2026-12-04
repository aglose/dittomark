package app.pkg

class Acc {
    var a: Int = 0
        /* @see privateSet */
        private set
    var b: Int = 0
        /* @see bareSet */
        set
    val c: Int
        /* @see bareGet */
        get
    var d: Int
        /* @see bodyGet */
        get() = 1
        /* @see bodySet */
        set(v) {}
}

val o1 = /** doc */ /* @see afterDoc */ object {}
val o2 = /* @see beforeDoc */ /** doc */ object {}
val s1 = 1; /* @see semi */
fun afterSemi() {}
class G<T> /* @see generic */ (val t: T)
data class Dc(/* @see dc */ val x: Int, /* @see dcVar */ var y: Int)
interface Ic {
    companion object {
        /* @see icFun */
        fun f() {}
    }
}
