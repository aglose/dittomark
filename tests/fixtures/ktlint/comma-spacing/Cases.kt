import kotlin.collections.List

/**
 * Doc with a,b and [a ,b].
 */
class Cases<A,B, C , D>(val a: Int ,val b: Int) {
    fun f(x: Int,y: Int) = listOf(x ,y)
    fun g() = mapOf<String,Int>("a,b" to 1 , "c" to 2)
    fun h() = arrayOf(1,2,)
    fun i(m: Map<String, List<Int>>,) = m
    fun j() = intArrayOf(
        1,
        2
        , 3,
    )
    fun k() = listOf(1,/* c */2)
    fun l() = listOf(1, /* c */2 /* d */ , 3)
    fun m() = listOf(1, // c
        2)
    fun n() = listOf(1 // c
        , 2)
    fun o(vararg x: Int) = x[0]
    fun p() = when (1) {
        1,2 -> 0
        3 , 4 -> 1
        else -> 2
    }
    fun q() = { a: Int,b: Int -> a + b }
    fun r() = Pair<Int,Pair<Int,Int>>(1,Pair(2,3))
    fun s() = "${listOf(1,2)}"
    fun t(a: Array<Int>) = a[0]
    fun u() = listOf(1,	2)
}
