package up2

class X { operator fun invoke() = 1; val y = 1; fun z() = this }

fun f(a: Int, x: X, xs: X?, l: List<Int>, c: Boolean, s: String): Any {
    val v1 = (x.z())()
    val v2 = (xs?.z())?.y
    val v3 = (x.z)()
    val v4 = x.(z())()
    val v5 = (l[0])()
    val v6 = (1)()
    val v7 = (x)::class
    val v8 = (a) in l
    val v9 = !(a in l)
    val v10 = (a..a).step(1)
    val v11 = (a) as Any
    val v12 = (a as Int) as Any
    val v13 = (a is Int)
    val v14 = !(a is Int)
    val v15 = (x.y)
    val v16 = (x)[0]
    val v17 = (-a).toString()
    val v18 = (a++).toString()
    val v19 = -(a++)
    val v20 = -(a.inc())
    val v21 = ++(a)
    val v22 = (++a)++
    val v23 = (a) == 1 && (c)
    val v24 = c && (a == 1 || c)
    val v25 = (c && c) || c
    val v26 = (a + 1) * 2
    val v27 = (a * 1) + 2
    val v28 = a + (1 * 2)
    val v29 = (s + s).length
    val v30 = (x.z().z()).y
    val v31 = (l.map { it }).size
    val v32 = 1..(.5).toInt()
    val v33 = 1.0..(.5)
    val v34 = (a shl 1) + 1
    val v35 = a shl (1 + 1)
    val v36 = (a shl 1) shl 1
    val v37 = s ?: (s + s)
    val v38 = (s ?: s) + s
    val v39 = (s ?: s) in listOf(s)
    val v40 = (s ?: s) is String
    val v41 = (s ?: s) > s
    val v42 = s ?: (a to a)
    val v43 = (a / 2)..(a * 2)
    val v44 = -(1).toString()
    throw (IllegalStateException())
}

fun r(a: Int?): Int {
    run { return@run }
    val q = a ?: return (1)
    if (a == null) return (lbl@ 1)
    return (@Suppress("x") 1)
}

fun t(c: Boolean) = (if (c) 1 else 2)
fun u(c: Boolean): Int {
    val x = (if (c) 1 else 2)
    val y = listOf(1).map { (if (c) 1 else 2) }
    return if (c) (if (c) 1 else 2) else 3
}
