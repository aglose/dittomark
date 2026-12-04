package cases

fun t01() = if (1 == null) 1 else 1
fun t02() = if (1 == null) 1 else null
fun t03() = if (1 == null) 1 else { 1 }
fun t04() = if (1 == null) 1 else { null }
fun t05() = if (1 == null) null else 1
fun t06() = if (1 == null) null else null
fun t07() = if (1 == null) null else { 1 }
fun t08() = if (1 == null) null else { null }
fun t09() = if (1 == null) { 1 } else 1
fun t10() = if (1 == null) { 1 } else null
fun t11() = if (1 == null) { 1 } else { 1 }
fun t12() = if (1 == null) { 1 } else { null }
fun t13() = if (1 == null) { null } else 1
fun t14() = if (1 == null) { null } else null
fun t15() = if (1 == null) { null } else { 1 }
fun t16() = if (1 == null) { null } else { null }

fun u01() = if (null == 1) 1 else null
fun u02() = if (null == 1) null else 1
fun u03() = if (null == 1) { null } else { 1 }
fun u04() = if (1 == 1) null else null
fun u05() = if (1 == 1) { null } else { null }
fun u06() = if (null == null) null else 1
fun u07() = if (null == null) 1 else null

fun v01() = if (1 != null) 1 else 1
fun v02() = if (1 != null) 1 else null
fun v03() = if (1 != null) 1 else { 1 }
fun v04() = if (1 != null) 1 else { null }
fun v05() = if (1 != null) null else 1
fun v06() = if (1 != null) null else null
fun v07() = if (1 != null) { null } else { 1 }
fun v08() = if (1 != null) { null } else { null }
fun v09() = if (null != 1) 1 else null
fun v10() = if (null != 1) null else 1
fun v11() = if (1 != 1) null else null
fun v12() = if (null != null) 1 else null
fun v13() = if (null != null) null else 1

fun multipleExpressions(s: String?) {
    val x = if (s == null) {
        println("foo")
        null
    } else {
        "x"
    }
}

fun allowed() {
    val x: String? = "abc"
    if (x == null) println(x) else null
    if (x is String) println(x)
    if (x != null) { println(x) }
}

fun shapes(x: String?, y: String?) {
    // No else at all.
    if (x == null) null
    if (x == null) { null }
    if (x != null) null
    // Parentheses around null.
    val a = if (x == null) (null) else x
    val b = if (x == null) { (null) } else x
    val c = if (x != null) x else ((null))
    val d = if (x != null) x else { ((null)) }
    // Parentheses around the condition, or part of it.
    val e = if ((x == null)) null else x
    val f = if ((x) == null) null else x
    val g = if (x == (null)) null else x
    // Identity comparisons are not null checks.
    val h = if (x === null) null else x
    val i = if (x !== null) x else null
    // A null check combined with something else.
    val j = if (x == null || y == null) null else x
    val k = if (x != null && y != null) x else null
    val l = if (!(x == null)) x else null
    // Other constants in the null branch.
    val m = if (x == null) 0 else 1
    val n = if (x == null) "null" else x
    // Empty branches.
    val o = if (x == null) {} else x
    if (x == null) ; else println(x)
    if (x != null) println(x) else ;
    // A labeled or annotated null.
    val p = if (x == null) { lbl@ null } else x
    val q = if (x == null) lbl@ null else x
    // A comment beside null.
    val r = if (x == null) { /* nothing */ null } else x
    val s = if (x != null) x else /* nothing */ null
    // Else-if chains.
    val t = if (x == null) 1 else if (y == null) null else 2
    val u = if (x != null) 1 else if (y != null) 2 else null
    // Spread over lines.
    val v = if (x != null) {
        x.length
    } else {
        null
    }
    val w =
        if (x == null)
            null
        else
            x.length
    // Null with return.
    fun inner(): Int? {
        if (x == null) return null else return 1
    }
    val z = when {
        else -> if (x != null) x.length else null
    }
}
