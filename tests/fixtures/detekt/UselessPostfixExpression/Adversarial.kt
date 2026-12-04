package p

var gp = 0

class K(var a: Int, b: Int) {
    var c = 0
    fun f(): Int {
        var i = 0
        i = i++
        i = (i++)
        i = i++ + 1
        i = i++.inc()
        i += i++
        i = i--
        i = i!!
        i == i++
        a = a++
        this.a = this.a++
        i = /* c */ i++
        i = (i)++
        i = i ++
        val l = { i = i++ }
        if (true) i = i++
        foo(i = i++)
        return i++
    }
    fun g(): Int = run { return a++ }
    fun h(): Int { return c++ }
    fun h2(): Int { return gp++ }
    fun h3(): Int { return b++ }
    fun h4(): Int { return this.c++ }
    fun h5(): Int { val gp = 1; return gp++ }
    fun h6(): Int { return gp++ + 1 }
    fun h7(): Int { return (gp++) }
    fun h8(): Int { return -gp++ }
    fun h9(): Int { return gp++.toString().length }
    fun h10(): Int { return if (true) gp++ else 0 }
    fun h11(): Int { return l@ gp++ }
    fun h12(): Int { return@h12 gp++ }
    fun h13(): Int { return gp!! }
    fun h14(): Int { return gp++ + gp-- }
    fun h15(): Int { class X { val gp = 1 }; return gp++ }
    val p: Int get() { return gp++ }
    val q: Int get() { return c++ }
    val r = fun(): Int { return c++ }
    val s = { return gp++ }
}

val top: Int get() { return gp++ }

enum class En(var e: Int) {
    A(1) {
        val w = 1
        val acc: Int get() { return w++ }
        val acc2: Int get() { return gp++ }
    };
    val acc3: Int get() { return e++ }
}

object O {
    var z = 0
    val acc: Int get() { return z++ }
}

val after: Int get() { return gp++ }

fun t(x: Int) = x + gp++ 
fun u() { var y = 0; y = y++ ; y = y++ ?: 0; y = (y)++ }
fun v(a: Array<Int>) { a[0] = a[0]++ }
