package adv

import java.io.Serializable

annotation class Ann(val v: Long)

class S1 : Serializable {
    val serialVersionUID = -(100000L)
    val other = 100000L
    @Ann(100000) val annotated = 1
    companion object {
        private const val serialVersionUID = +100000L
        val nested = object : Serializable {
            val serialVersionUID = 100000L
        }
    }
    inner class Inner {
        val serialVersionUID = 100000L
    }
}

class S2 : Serializable {
    val serialVersionUID: Long get() = 100000L
    val delegated by lazy { 100000L }
}

object O : Serializable {
    val serialVersionUID = 100000L
    object Deeper {
        val serialVersionUID = 100000L
    }
}

class NotSer {
    companion object : Serializable {
        val serialVersionUID = 100000L
    }
}

enum class En : Serializable {
    A {
        val serialVersionUID = 100000L
    };
    val serialVersionUID = 100000L
}

fun local() {
    val serialVersionUID = 100000L
    class L : Serializable {
        val serialVersionUID = 100000L
        val `serialVersionUID2` = 100000L
    }
    val o = object : Serializable {
        val `serialVersionUID` = 1_0000_0L
    }
}

val literals = listOf(
    .12345,
    .1_2345,
    12345.0F,
    12345.0D.toInt(),
    1_2345e1,
    123e12345,
    1__000,
    1_000__000,
    0_001,
    00001,
    10000uL,
    10000UL,
    0XFFFFFF,
    0B1111111,
    1_000.000_000_1,
    1000.5_5,
    1E5,
    12345E-5f,
    1.0e+1_2345,
)

fun prefixes() {
    val a = -100000
    val b = !100000
    val c = -(-100000)
    val d = 100000.inc()
    val e = 100000..200000
    val f = "${100000}"
    val g = arrayOf(100000)[0]
}

@Suppress("UnderscoresInNumericLiterals")
val suppressed = 100000
