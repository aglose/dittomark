package cases

var test1 = 1
val withGetter get() = 42
val test3 = null
const val TOP = 1
val top2 = TOP
val top3 = TOP + 1
val top4 = (TOP + 1) * 2 - 3 / 4 % 5
val top5 = -1
val top6 = +1
val top7 = !true
val top8 = 1 shl 2
val top9 = 1 == 2
val top10 = "a" + "b"
val top11 = "a$TOP"
val top12 = "a${TOP}"
val top13 = "a\n\u0041"
val top14 = 'c'
val top15 = 1.5
val top16 = 1.5f + 2L
val top17 = true
val top18 = LATER
const val LATER = 2
val top19 = Other.X
val top20 = `TOP`
val `top 21` = 1
val top22: Int = 1
val top23 by lazy { 1 }
val top24: Int
    get() = 1
val top25 = 1
    get
val top26 = 1
    private set
lateinit var top27: String
val top28 = (1)
val top29 = ((TOP))
val top30 = TOP.toString()
val top31 = """raw"""
val top32 = """raw $TOP"""
val top33 = ""
val top34 = 1 as Int
val top35 = unknown
@JvmField val top36 = 1
@JvmField @Deprecated("x") val top37 = 1
@Deprecated("x") val top38 = 1
@kotlin.jvm.JvmField val top39 = 1
@[JvmField] val top40 = 1
@field:JvmField val top41 = 1
@JvmField() val top42 = 1
actual val top43 = 1
override val top44 = 1
private val top45 = 1
internal val top46 = 0x1F
val String.ext get() = 1
val top47 = 1 + /* c */ 2
val top48 = 1 +
    2
val top49 = 1.0 / 3
val top50 = 1L
val top51 = 1u
val top52 = 0b11

@Suppress("MayBeConstant")
val suppressed = 1
@Suppress("MayBeConst")
val suppressedAlias = 1

class C {
    val inClass = 1
    companion object {
        val inCompanion = 1
        const val CC = 1
        val usesCC = CC
        val usesTop = TOP + CC
        @JvmField val jf = "x"
        val usesLaterInObject = AFTER
        const val AFTER = 3
    }
    object Nested {
        val inNested = 1
        val usesOuterCompanion = CC
        val usesOwn = OWN
        const val OWN = 1
    }
    fun f() {
        val local = 1
        val o = object {
            val inLiteral = 1
        }
    }
}

object Top {
    const val A = 1
    object Inner1 {
        const val A = 2
        val x = A
    }
    val afterInner = A
    object Inner2 {
        val y = A
        const val B = 3
    }
    val usesB = B
    val z = A + 1
    val lit = object {
        val inLiteral = 1
    }
    val afterLiteral = A
}

interface I {
    companion object {
        val inInterfaceCompanion = 1
    }
}

enum class E {
    X;
    val inEnum = 1
    companion object { val inEnumCompanion = 1 }
}

val anonymous = object {
    val inLiteral2 = 1
    fun f() = object { val deeper = 1 }
}

fun g() {
    object { val inLocalLiteral = 1 }
}
