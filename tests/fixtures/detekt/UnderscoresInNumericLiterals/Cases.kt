package fixtures.underscoresinnumericliterals

import java.io.Serializable

val int1000 = 1000
val int1_000_000 = 1_000_000
val int1000000 = 1000000
val float1000f = 1000f
val negFloat1000f = -1000f
val negFloat1_000f = -1_000f
val long1000000L = 1000000L
val doubleWithDecimals = 1_000_000.00_000_000

fun testFunction(testParam: Int = 1000) {}
fun testFunctionLong(testParam: Int = 1000000) {}

annotation class IntRange(val from: Int, val to: Int)

fun setCustomDimension(@IntRange(from = 0, to = 10) index: Int, value: String?) {}
fun setCustomDimension2(@IntRange(from = 0, to = 1000000) index: Int, value: String?) {}

val nonStandard = 1000_00_00
val binary = 0b1011
val binaryLong = 0b10111011101110111011
val binaryUpper = 0B10111011101110111011
val hex = 0x1facdf
val hexUpper = 0xFFFFFF
val hexPrefixUpper = 0XFFFFFF
val hexLong = 0xFFFFFFFFL
val hexEndsInD = 0xABCDEFD
val hexEndsInF = 0xABCDEFF
val hexUnderscores = 0xFF_FF_FF_FF
val hexOddUnderscores = 0xF_FFFF_FF

object TestSerializable : Serializable {
    private val serialVersionUID = 314159L
}

object NotSerializable {
    private val serialVersionUID = 314159L
}

object NotSerializableUnderscores {
    private val serialVersionUID = 314_159L
}

class InCompanionNegative : Serializable {
    companion object {
        private const val serialVersionUID = -43857148126114372L
    }
}

class InCompanionPositive : Serializable {
    companion object {
        private const val serialVersionUID = 43857148126114372L
    }
}

class InClassNegative : Serializable {
    private val serialVersionUID = -43857148126114372L
}

class InClassPositive : Serializable {
    private val serialVersionUID = 43857148126114372L
}

val int10000 = 10000
val floatWithDecimals = 30_000_000.1415926535897932385f
val pi = 3.1415926535897932385
val double3000 = 3000.1415926535897932385
val float1000000 = 1000000.31415926535f
val string = "1000000.3141592"

// --- more shapes ---

class QualifiedSerializable : java.io.Serializable {
    companion object {
        private const val serialVersionUID = 43857148126114372L
    }
}

class SerializableWithOthers : Any(), Comparable<Int>, Serializable {
    override fun compareTo(other: Int) = 0

    companion object {
        private const val serialVersionUID = 43857148126114372L
        private const val otherConstant = 43857148126114372L
        private const val nonStandardUid = 4385_7148126114372L
        val serialVersionUIDSum = 43857148126114372L + 10000L
    }
}

class SerialUidShapes : Serializable {
    companion object {
        private const val serialVersionUID = +43857148126114372L
        private val other = listOf(43857148126114372L)
    }

    object Nested {
        private const val serialVersionUID = 43857148126114372L
    }

    object NestedSerializable : Serializable {
        private const val serialVersionUID = 4385_7148126114372L
    }

    fun local() {
        val serialVersionUID = 43857148126114372L
    }

    val serialVersionUID: Long
        get() = 43857148126114372L
}

class CompanionIsSerializable {
    companion object : Serializable {
        private const val serialVersionUID = 43857148126114372L
    }
}

class ParenthesizedUid : Serializable {
    companion object {
        private const val serialVersionUID = (43857148126114372L)
    }
}

class DoubleNegUid : Serializable {
    companion object {
        private const val serialVersionUID = - -43857148126114372L
    }
}

class DelegatedUid : Serializable {
    companion object {
        private val serialVersionUID by lazy { 43857148126114372L }
    }
}

class `serialVersionUID in back ticks` : Serializable {
    companion object {
        private const val `serialVersionUID` = 43857148126114372L
    }
}

val serialVersionUID = 43857148126114372L

val suffixes = listOf(
    100000L,
    100000f,
    100000F,
    100000u,
    100000U,
    100000uL,
    100000UL,
    100_000u,
    1000_00u,
    100000.0,
    100000.0f,
    100000.0F,
    1e10,
    1e100000,
    100000e5,
    100000E5,
    1.0e100000,
    1.5E-100000,
    100000e+5,
    100000e-5f,
    1_000e5,
    1_000.0e5,
    .5,
    .123456789,
    0.123456789,
    0.5f,
    00012,
    000012,
    12345,
    1234,
    123,
    0,
    9,
)

val grouping = listOf(
    1_000,
    10_000,
    100_000,
    1_000_000,
    1_0,
    1_00,
    1_0000,
    1000_000,
    1__000,
    1_000_,
    10_00_000,
    1_000_0000,
    12_34_56,
    1_2,
    1_000L,
    1_00L,
    1_000f,
    1_00f,
    1_000.5,
    1_00.5,
    1_00.5f,
    1_000.5_5,
    1.5_5,
    1.55_555,
    1.1_000_000,
    10000_000,
    100_000_000_000L,
    1000_000_000_000L,
)

val negatives = listOf(-100000, -1_00, - 100000, +100000, -(100000), -100000L, -100000.5f)

fun usage(x: Int): Int {
    val arr = IntArray(100000)
    val range = 0..100000
    val shifted = 1 shl 100000
    if (x == 100000 || x > 99999) return 100000
    when (x) {
        10000 -> return 1
        in 20000..30000 -> return 2
    }
    return x + 100000 * 2
}

enum class E(val v: Int) {
    A(100000),
    B(1_00),
}

const val CHAR = '1'
const val BOOL = true
val NULL = null

@Suppress("UnderscoresInNumericLiterals")
val suppressed = 100000

class Suppressed {
    @Suppress("UnderscoresInNumericLiterals")
    fun f() = 100000 + 1_00
}
