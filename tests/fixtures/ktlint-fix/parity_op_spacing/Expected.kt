package test.pkg

val a = 1
val b = 2
val c = 3
var d: Int = 4

fun f(
    x: Int = 1,
    y: Int = 2,
): Int = x + y

fun g(x: Int) =
    when (x) {
        1 -> "a"
        2 -> "b"
        3 -> "c"
        else -> "d"
    }

val l = listOf(1).map { it -> it * 2 }
val m = listOf(1).map { it -> it / 2 }
val n = { x: Int, y: Int -> x - y }

fun h(
    x: Int?,
    y: Int,
): Int {
    var z = x ?: y
    z += 1
    z -= 1
    z *= 2
    z /= 2
    z %= 2
    val p = z > 1 && z < 3 || z == 2
    val q = z != 1
    val r = z === y
    val s = z !== y
    val t = z >= 1
    val u = z <= 1
    val v = 1 shl 2
    val w = 1 shl (2)
    val w2 = (1) shl 2
    val w3 = (1) shl (2)
    val k = foo(a = 1, b = 2, c = 3)
    val i = -1
    val j = 1 + -1
    val o =
        1 +
            2
    val o2 = 1
    +2
    val e = x ?: return 0
    val t2 = 1/*c*/ + /*d*/2
    return z
}

annotation class Ann(
    val v: Int = 1,
)

@Ann(v = 2)
class K<T : Any>(
    val x: T? = null,
) {
    val f: (Int) -> Int = { it }
    val g: (Int) -> Int = { it }
    val h: (Int) -> Int = { it }

    fun <R> m(
        x: List<*>,
        vararg y: Int,
    ) = foo(*y)

    val z = x + 1
}

typealias F = (Int) -> Unit

val x = if (a > b) a else b
val arr = intArrayOf(1)
val y = arr[0] + arr[0]
