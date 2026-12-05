@file:Suppress("x")
@file :JvmName("Cases")

package p

interface I
interface J
open class Base(val x: Int)

class A:I
class B : I
class C :I
class D: I
class E(val a: Int):Base(a), J
class F(val a :Int, val b:Int) : Base(a)
class G(
    val a: Int,
) : I

object O:I
object P : I
val q = object: I {}
val r = object :I {}

class H<T:Comparable<T>, U : Any>(val t: T) where T :Any, U: I {
    constructor(): this(error(""))
    constructor(x: Int) :this(error(""))
    constructor(x: Long):this(error(""))
}

fun <T: Any> f(a:Int, b : Int):Int = a + b
fun g() : Int = 1
fun h()
    : Int = 1
fun i(): /* c */ Int = 1
fun j() /* c */: Int = 1
val k: Int
    get():Int = 1
val l = { a:Int, b : Int -> a + b }
val m: (a:Int) -> Int = { it }

class Ann {
    @get:JvmName("x")
    val a = 1
    @get : JvmName("y")
    val b = 1
    @set:[JvmName("z")]
    var c = 1
    @get :JvmName("w")
    val d = 1
}

fun n() {
    try {
    } catch (e:Exception) {
    }
    val (x, y) = Pair(1, 2)
    val z: Int
        = 1
    for (i:Int in 0..1) {}
    val s = "a:b"
    val t = if (true) 1 else 2
    val u = listOf(1).map { v: Int -> v }
}

enum class En:I { X, Y }
typealias Ta = Map<String, Int>
