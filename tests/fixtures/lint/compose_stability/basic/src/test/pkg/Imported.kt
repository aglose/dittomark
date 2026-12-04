package test.pkg

import androidx.compose.runtime.Composable
import com.skydoves.compose.stability.runtime.TraceRecomposition

@TraceRecomposition
fun MissingComposable() {}

@TraceRecomposition
@Composable
fun Fine() {}

@Composable
@TraceRecomposition(tag = "x", threshold = 3)
fun FineReversed() {}

@TraceRecomposition(
    tag = "multi",
    threshold = 2,
)
fun MultiLine(a: Int) {}

@androidx.compose.runtime.Composable @TraceRecomposition fun FqComposable() {}

@com.skydoves.compose.stability.runtime.TraceRecomposition fun FqTrace() {}

@TraceRecomposition fun `back ticked name`() {}

@TraceRecomposition
@JvmName("renamedJvm")
fun JvmNamed() {}

@TraceRecomposition
internal fun InternalOne() {}

@TraceRecomposition
private fun PrivateOne() {}

@TraceRecomposition
suspend fun SuspendOne() {}

@TraceRecomposition
fun String.ExtensionOne() {}

@TraceRecomposition
inline fun <reified T> ReifiedOne() {}

class Holder @TraceRecomposition constructor(val x: Int) {
    @TraceRecomposition
    fun member() {}

    @TraceRecomposition
    @Composable
    fun composableMember() {}

    @TraceRecomposition
    constructor() : this(1)

    val prop: Int
        @TraceRecomposition get() = 1

    @get:TraceRecomposition
    val prop2: Int = 2

    @TraceRecomposition
    val prop3: Int = 3

    companion object {
        @TraceRecomposition
        @JvmStatic
        fun inCompanion() {}
    }
}

object Single {
    @TraceRecomposition fun inObject() {}
}

interface Api {
    @TraceRecomposition
    fun abstractOne()

    @TraceRecomposition
    fun defaultOne() {}
}

abstract class Base {
    @TraceRecomposition
    abstract fun abstractMember()
}

val anon = object {
    @TraceRecomposition
    fun inAnonymous() {}
}

fun outer() {
    @TraceRecomposition
    fun local() {}
    local()
    val lambda = @TraceRecomposition { }
    val anonFun = @TraceRecomposition fun() {}
}

@Composable
fun ComposableOuter() {
    @TraceRecomposition
    fun localInComposable() {}
}

@Suppress("unused")
@TraceRecomposition
fun SuppressedNot() {}

