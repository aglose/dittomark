package up

annotation class Ann

fun f(a: Int, b: Int, c: Boolean, d: Boolean, l: List<Int>, s: String?, g: () -> Int, h: (Int) -> Int): Any {
    val v1 = (@Ann a)
    val v2 = (lbl@ { 1 })
    val v3 = ( /* c */ a )
    val v4 = (/** kdoc */ a)
    val v5 = (a // trailing
    )
    val v6 = "${(a)}"
    val v7 = (g)()
    val v8 = (h)(1)
    val v9 = (::f)
    val v10 = (s!!)!!
    val v11 = (a.inc()).dec()
    val v12 = s ?: (s ?: "")
    val v13 = (s ?: "") ?: ""
    val v14 = -(-a)
    val v15 = -(+a)
    val v16 = !(!c)
    val v17 = (c && d) && c
    val v18 = c && (d && c)
    val v19 = (c || d) || c
    val v20 = (a + b) + a
    val v21 = a - (b - a)
    val v22 = (a as Int) < b
    val v23 = (a is Int) == c
    val v24 = when ((a
        + b)) { 1 -> 1; else -> 2 }
    val v25 = when (a) { (b
        + 1) -> 1; else -> 2 }
    val v26 = when (a) { 1 -> (a
        + b); else -> 2 }
    val v27 = l[(a
        + b)]
    for (i in (a
        ..b)) {}
    while ((c
        || d)) {}
    if ((c
        && d)) {}
    val v28 = if (c) (a
        + b) else 0
    val v29 = listOf((a
        + b))
    val v30 = when (a) { 1 if (c
        || d) -> 1; else -> 2 }
    val v31 = (if (c) 1 else 2) + 1
    val v32 = 1 + (if (c) 1 else 2)
    val v33 = listOf(if (c) 1 else 2, (if (c) 1 else 2))
    val v34 = (when (a) { else -> 1 }) + 1
    val v35 = (try { 1 } catch (e: Exception) { 2 }) + 1
    val v36 = (a)++
    val v37 = (object {})
    val v38 = (fun() = 1)
    var v39: Any = 1
    v39 = (fun() = 1)
    v39 = (a)
    v39 += (a)
    val v40 = (a).let { it }
    val v41 = (a)?.let { it }
    val v42 = arrayOf((1))
    val v43 = (if (c) 1 else 2)
    val v44 = ((a))
    val v45 = (a) to (b)
    val v46 = a to (b to a)
    val v47 = (a to b) to a
    val v48 = (a ?: b) == b
    val v49 = (a * b) + a
    val v50 = a..(b + 1)
    val v51 = ("x")()
    val v52 = (this)
    val v53 = (super.toString())
    val v54 = (l[0])
    return (a)
}

fun g2(x: Int) = (x)
fun g3(x: Int = (1)) = x
val p1 get() = (1)
class K((val a: Int))
class Q : Comparable<Q> by (TODO())
fun lam(l: List<Int>) {
    l.map ({ it })
    l.map() ({ it })
    run(({ 1 }))
    val x = l
    ({ 1 })
    l.size
    ({ 2 })
    foo()
    ({ 3 })
    x[0]
    ({ 4 })
}
fun foo() {}
