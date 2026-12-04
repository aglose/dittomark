import kotlin.collections.*

annotation class Ann(val x: Int)

@Ann(x=1)
class Cases(val p: Int=0) {
    val a=1
    val b = 1+2
    val c = 1 +2
    val d = 1+ 2
    val e = 1 + 2
    val f = -1
    val g = - 1
    val h = 1-2*3/4%5
    val i = a>b && b<a
    val j = a>=b||b<=a
    val k = a==b && a!=b && a===b && a!==b
    val l: List<Int> = listOf<Int>()
    val m: List<*> = l
    val n = l ?: m
    val o = l?:m
    val p2 = 1 to 2
    val q = 1 to(2)
    val r = (1)to 2
    val s = { x: Int->x }
    val t: (Int)->Int = { it }
    val u = "${a+b}"
    val w = 1 +
        2
    val y = 1 /* c */+ 2
    val z = 1 +/* c */ 2
    var aa = 0

    fun f(vararg x: Int) = x.size
    fun g()=f(*intArrayOf(1))
    fun h(): Int {
        aa+=1
        aa -=1
        aa*= 2
        aa /=2
        aa%=3
        aa=4
        when (aa) {
            1->{}
            2 -> {}
            else ->{}
        }
        val (x1, x2)=Pair(1, 2)
        return x1+x2
    }
    fun <T> i(t: T) where T : Comparable<T> = t
    fun j() = !true
    fun k() = a shl 2
    fun l2() = a.shl(2)
}

typealias Fn=(Int) -> Int
