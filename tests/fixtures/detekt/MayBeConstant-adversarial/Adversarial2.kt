package mbc

const val TOP = 1
const val `TICK` = 2

val a1 = TOP
val a2 = `TICK`
val a3 = TICK
val a4 = (TOP + 1) * 2
val a5 = -1
val a6 = 1 - -1
val a7 = "x" + "y"
val a8 = "a\$b"
val a9 = """raw"""
val a10 = $$"multi $dollar"
val a11 = $$"multi $$dollar"
val a12 = 'c'
val a13 = 1.5f
val a14 = true
val a15 = null
val a16 = 1 shl 2
val a17 = 1 % 2
val a18 = TOP.toLong()
val a19 = mbc.TOP
val a20 = (((1)))
val a21 = 1 + "s"
val a22 = 0x1F
val a23 = 1_000L
val a24: Int = 1
@JvmField val a25 = 1
@[JvmField] val a26 = 1
@field:JvmField val a27 = 1
@Deprecated("x") @JvmField val a28 = 1
@JvmField @Deprecated("x") val a29 = 1
private val a30 = 1
internal val a31 = 2
lateinit var a32: String
val a33 = 1;
val a34 = 1; get
val a35 = 1
    get
val a36 = 1
    private set
val a37 = 1
    @Ann get
val a38 by lazy { 1 }
val a39 = 1 /* c */ + /* d */ 2
val a40 = "a" "b"
val a41 = ""
val a42 = """
    multi $TOP
"""
val a43 = "${1}"
val a44 = 1 + TOP
val a45 = 1..2
val a46 = 1 == 1
val a47 = !true
val a48 = 1 as Int
val a49 = (1)
expect val a50: Int
actual val a51 = 1
val a52 = ""
    get

object O {
    val o1 = 1
    const val OC = 1
    val o2 = OC
    val o3 = TOP + OC
    object Inner {
        val i1 = OC
        const val IC = 1
    }
    val o4 = IC
    class C {
        val c1 = 1
        object CO {
            val co1 = OC
            const val OC = 5
        }
        companion object {
            val cc1 = OC
        }
    }
    val o5 = OC
    @Suppress("MayBeConstant") val o6 = 1
    val o7 = object {
        val lit = 1
    }
    val o8 = run {
        class Local {
            object LO { const val OC = 3 }
        }
        2
    }
    val o9 = OC
    override val o10 = 1
    open val o11 = 2
    fun f() {
        val local = 1
    }
}

class K {
    val k1 = 1
    companion object {
        val k2 = 1
        val k3 = k2
    }
    companion object Named
}

enum class E {
    A {
        val e1 = 1
    };
    companion object { val e2 = 1 }
}

interface I {
    companion object { val i1 = 1 }
}

data object DO { val d1 = 1 }

fun topf() {
    object Local { val l1 = 1 }
}

val tail = 1
    get
