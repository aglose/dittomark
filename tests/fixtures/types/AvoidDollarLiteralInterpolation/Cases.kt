package avoiddollar

const val CONST_DOLLAR = "$"
val topValDollar = "$"
val topValCharDollar = '$'
val topValEscapedDollar = "\$"
val topValAlias = topValDollar
val topValWithGetter: String
    get() = "$"
var topVarDollar = "$"
val topValNotDollar = "a"
val topValConcat = "$" + ""
val topValByLazy by lazy { "$" }

open class Base {
    open val openDollar = "$"
    open val finalOverriddenDollar = "$"
    val finalDollar = "$"
}

class Sub : Base() {
    override val openDollar = "$"
}

open class OpenSub : Base() {
    override val openDollar = "$"
    final override val finalOverriddenDollar: String = "$"
}

interface Iface {
    val ifaceDollar: String
        get() = "$"
}

fun test(paramDollar: String = "$") {
    val localDollar = "$"
    val localChar = '$'
    val localEscaped = "\$"
    val localOther = "abc"
    val localRef = localDollar
    var localVar = "$"

    // Positive: regular strings
    val a1 = "${'$'}"
    val a2 = "${"$"}"
    val a3 = "${"\$"}"
    val a4 = "$localDollar"
    val a5 = "${localDollar}"
    val a6 = "$localChar"
    val a7 = "$localEscaped"
    val a8 = "$localRef"
    val a9 = "$topValDollar"
    val a10 = "$CONST_DOLLAR"
    val a11 = "${Base().finalDollar}" // DotQualified, not NameRef -> negative!
    val a12 = "$topValAlias"

    // Positive: raw strings
    val r1 = """${'$'}"""
    val r2 = """${"$"}"""
    val r3 = """$localDollar"""
    val r4 = """${"\$"}"""

    // Positive: multi-dollar strings
    val m1 = $$"$${'$'}"
    val m2 = $$"$${"$"}"
    val m3 = $$"$$localDollar"
    val m4 = $$"""$${'$'}"""
    val m5 = $$$"$$${'$'}"

    // Single-dollar prefix $"..." is NOT multi-dollar (length 1)
    val s1 = $"${'$'}"

    // Negative: non-dollar or non-final/var/getter/parameter/expression
    val n1 = "hello \$world"
    val n2 = "$localOther"
    val n3 = "$localVar"
    val n4 = "$topVarDollar"
    val n5 = "$topValWithGetter"
    val n6 = "$topValNotDollar"
    val n7 = "$topValConcat"
    val n8 = "$topValByLazy"
    val n9 = "$paramDollar"
    val n10 = "${1 + 2}"
    val n11 = "${'$'}${'$'}"
    val n12 = $$"$${'$'}$$"
    val n13 = $$"$foo"
    val n14 = "${'$'.toString()}"
    println("$a1 $a2 $a3 $a4 $a5 $a6 $a7 $a8 $a9 $a10 $a11 $a12 $r1 $r2 $r3 $r4 $m1 $m2 $m3 $m4 $m5 $s1")
    println("$n1 $n2 $n3 $n4 $n5 $n6 $n7 $n8 $n9 $n10 $n11 $n12 $n13 $n14")
}

class Holder(val ctorVal: String = "$") {
    val memberFinal = "$"
    open val memberOpen = "$"
    fun m(sub: Sub) {
        val x1 = "$memberFinal"
        val x2 = "$memberOpen"
        val x3 = "$ctorVal"
        println("$x1 $x2 $x3")
    }
}

@Suppress("AvoidDollarLiteralInterpolation")
fun suppressed() {
    val s = "${'$'}"
    println(s)
}
