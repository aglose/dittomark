package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import com.skydoves.compose.stability.runtime.TraceRecomposition

@SuppressLint("TraceRecompositionOnNonComposable")
@TraceRecomposition
fun SuppressedImported() {}

object WithStatic {
    @TraceRecomposition
    @JvmStatic
    fun staticInObject() {}
}

class Outer {
    companion object Named {
        @TraceRecomposition
        @JvmStatic
        @Composable
        fun composableStatic() {}

        @TraceRecomposition
        fun notStatic() {}
    }
}

@TraceRecomposition
@JvmOverloads
fun Overloaded(a: Int = 1, b: Int = 2) {}

class Props(@get:TraceRecomposition val ctorProp: Int) {
    var mutable: Int = 0
        @TraceRecomposition set(value) { field = value }

    @set:TraceRecomposition
    var mutable2: Int = 0

    val isOpen: Boolean
        @TraceRecomposition get() = true

    val composed: Int
        @Composable @TraceRecomposition get() = 1

    @get:Composable
    val composed2: Int
        @TraceRecomposition get() = 1

    @get:JvmName("customName")
    val renamed: Int
        @TraceRecomposition get() = 1
}

val topLevelProp: Int
    @TraceRecomposition get() = 1

enum class E {
    A {
        @TraceRecomposition
        override fun f() {}
    };

    @TraceRecomposition
    open fun f() {}
}

@TraceRecomposition @Composable fun Ok1() {}

@[TraceRecomposition Composable] fun Ok2() {}

@[TraceRecomposition] fun InBrackets() {}

@Deprecated("x") @TraceRecomposition fun AfterOther() {}

/** Doc. */
@TraceRecomposition
fun WithDoc() {}

fun interface Fi {
    @TraceRecomposition
    fun call()
}

@TraceRecomposition
@kotlin.jvm.JvmName("twoNames")
fun TwoNames() {}
