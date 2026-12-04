package test.pkg

import androidx.compose.runtime.Composable
import com.skydoves.compose.stability.runtime.TraceRecomposition

@JvmInline
value class V(val x: Int)

@TraceRecomposition
fun TakesValue(v: V) {}

@TraceRecomposition
fun ReturnsValue(): V = V(1)

@TraceRecomposition
internal fun InternalValue(v: V) {}

@TraceRecomposition
@JvmName("named")
fun NamedValue(v: V) {}

class P {
    @get:TraceRecomposition
    private val priv: Int = 1

    @get:TraceRecomposition
    val valueProp: V = V(1)

    @get:TraceRecomposition
    @JvmField
    val jf: Int = 1

    companion object {
        @get:TraceRecomposition
        @JvmStatic
        val cp: Int = 1

        @TraceRecomposition
        @JvmStatic
        @JvmName("renamedStatic")
        fun staticRenamed() {}
    }
}

interface I {
    companion object {
        @TraceRecomposition
        @JvmStatic
        fun inIfaceCompanion() {}
    }
}

fun host() {
    class Local {
        @TraceRecomposition
        fun inLocalClass() {}
    }
    val o = object {
        @TraceRecomposition
        fun inLocalObject() {}
    }
}

@TraceRecomposition
fun takesLambda(block: () -> Unit) {}

@TraceRecomposition
fun Int.ext(): Int = this

@get:TraceRecomposition
val String.extProp: Int get() = 1

@TraceRecomposition
fun <T> generic(t: T) {}

@TraceRecomposition
fun takesResult(r: Result<Int>) {}

@TraceRecomposition
fun takesUInt(r: UInt) {}

@TraceRecomposition
fun takesNullableV(v: V?) {}

class Privates {
    private val customGet: Int
        @TraceRecomposition get() = 1

    private var customSet: Int = 0
        @TraceRecomposition set(value) { field = value }

    private var defaultSet: Int = 0
        @TraceRecomposition set

    var privateSetter: Int = 0
        @TraceRecomposition private set

    @get:TraceRecomposition
    const val NOT_A_CONST_IN_CLASS = 1

    val island: Int
        @TraceRecomposition get() = 1

    var isOn: Boolean = false
        @TraceRecomposition set(value) { field = value }

    var `is`: Int = 0
        @TraceRecomposition get() = 1
}

object Consts {
    @get:TraceRecomposition
    const val C = 1

    @get:TraceRecomposition
    lateinit var late: String
}

@get:[TraceRecomposition Deprecated("x")]
val grouped: Int = 1
