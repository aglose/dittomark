/**
 * See [ String ] and [Int].
 */
annotation class Ann(val v: IntArray)

@Ann(v = [ 1, 2 ])
class A

@Ann(v = [1, 2 ] )
class B

@Ann(v = [
    1,
    2,
])
class C

@Ann(v = [ ])
class D

fun f(a: IntArray, m: Map<String, Int>) {
    val x = a [0]
    val y = a[ 0]
    val z = a[0 ]
    val w = a [ 0 ]
    val v = a[
        0
    ]
    val u = m ["k"]
    val t = a[a[ 1 ]]
    val s = "a [ b ]"
    val r = a[/* c */ 0]
    val q = a[0 /* c */ ]
    val p = a	[0]
    val o = a[0] [1]
}

@[ Suppress("x") ]
fun g() {}
