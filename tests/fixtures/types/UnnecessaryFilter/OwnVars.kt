package own.vars

fun foo(x: Any?) {}
fun foo2(x: Int) {}
class Box(val items: List<Int>) {
    val kept = items.filter { it > 1 }
    fun useKept() = kept.size
    fun useKeptReturn(): Int {
        return kept.size
    }
    private val priv = items.filter { it > 1 }
    fun usePriv(): Int {
        val c = priv.size
        return c
    }
}

val topFiltered = listOf(1, 2).filter { it > 1 }
fun useTop() = topFiltered.size
fun useTop2(): Int {
    return topFiltered.size
}

fun v1(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x.size
}
fun v2(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val c = x.size
    return c
}
fun v3(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x.size + 1
}
fun v4(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return foo2(x.size).hashCode()
}
fun v5(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    x.size
    return 1
}
fun v6(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.size
    val z = x.isEmpty()
    return y
}
fun v7(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    foo(x)
    return x.size
}
fun v8(l: List<Int>): Int {
    var x = l.filter { it > 1 }
    return x.size
}
fun v9(l: List<Int>): Int {
    val x: List<Int> = l.filter { it > 1 }
    return x.size
}
fun v10(l: List<Int>): Boolean {
    val x = l.filter { it > 1 }
    return x.isEmpty()
}
fun v11(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val s = "$x"
    return x.size
}
fun v12(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val s = "${x.size}"
    return x.size
}
fun v13(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    l.forEach { val x = it; foo2(x) }
    return x.size
}
fun v14(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    l.forEach { x -> foo2(x) }
    return x.size
}
fun v15(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return foo(x = 1).hashCode() + x.size
}
fun v16(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x?.size
    return 1
}
fun v17(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x!!.size
}
fun v18(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = (x).size
    return 1
}
fun v19(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    l.run {
        return x.size
    }
}
fun v20(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val f = { x.size }
    return 1
}
fun v21(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val f = { val y = x.size; y }
    return 1
}
fun v22(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    if (l.isEmpty()) {
        return x.size
    }
    return 0
}
fun v23(l: List<Int>) {
    val x = l.filter { it > 1 }
    val y = x.count()
}
fun v24(l: List<Int>) {
    val x = l.filter { it > 1 }
    val y = x?.count()
}
fun v25(l: List<Int>): Int? {
    val x = l.filter { it > 1 }
    return x?.firstOrNull()
}
fun v26(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.first()
    return y
}
fun v27(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.first { it > 3 }
    return y
}
fun v28(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.size
    return x.size
}
fun v29(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.also { }.size
    return 1
}
fun v30(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x::size
    return 1
}
fun v31(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = run { x.size }
    return 1
}
fun v32(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return if (l.isEmpty()) x.size else 0
}
fun v33(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    when {
        l.isEmpty() -> return x.size
    }
    return 0
}
fun v34(l: List<Int>): Int = l.run {
    val x = filter { it > 1 }
    return x.size
}
fun v35(l: List<Int>): Int {
    val (a, b) = l.filter { it > 1 }.let { 1 to 2 }
    return a
}
fun v36(l: List<Int>): Int {
    val x by lazy { l.filter { it > 1 } }
    return x.size
}
fun v37(l: List<Int>): Int {
    lateinit var x: List<Int>
    x = l.filter { it > 1 }
    return x.size
}
fun v38(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val y = x.size
    val x2 = x
    return y
}
fun v39(l: List<Int>): Int {
    val x = l.filter { it > 1 }.also { println(it) }
    return x.size
}
fun v40(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    val z = x
        .size
    return z
}
fun v41(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x
        .count()
}
fun v42(l: List<Int>): Int {
    for (i in 1..2) {
        val x = l.filter { it > i }
        return x.size
    }
    return 0
}
fun v43(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x.size
}
fun v44(l: List<Int>): Int {
    val x = l.filter { it > 1 }
    return x.size
}
class Cls(val l: List<Int>) {
    fun m(): Int {
        val x = l.filter { it > 1 }
        return x.size
    }
    val x = 3
    fun n(): Int {
        val x = l.filter { it > 1 }
        return x.size
    }
    fun o(): Int {
        val y = l.filter { it > 1 }
        return this.x + y.size
    }
}
