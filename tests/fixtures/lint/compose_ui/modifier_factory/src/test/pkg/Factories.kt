package test.pkg

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

fun Modifier.fine(): Modifier = this.padding(1.dp)

fun noReceiver(): Modifier = Modifier

fun ColumnScope.wrongReceiver(): Modifier = Modifier

fun Modifier?.nullableReceiver(): Modifier = Modifier

fun String?.nullableWrongReceiver(): Modifier = Modifier

fun <T> T.typeParameterReceiver(): Modifier = Modifier

fun androidx.compose.ui.Modifier.qualifiedReceiver(): Modifier = this

fun Modifier.Element.elementReceiver(): Modifier = this

fun (() -> Unit).functionReceiver(): Modifier = Modifier

fun qualifiedReturn(): androidx.compose.ui.Modifier = Modifier

fun nullableReturn(): Modifier? = null

fun blockBody(): Modifier {
    return Modifier
}

@Composable
fun composableFactory(): Modifier = Modifier

suspend fun suspendFactory(): Modifier = Modifier

fun notAModifier(): String = ""

abstract class Base {
    abstract fun createModifier(): Modifier
    open fun Modifier.member(): Modifier = this
    fun ColumnScope.memberWrong(): Modifier = Modifier
}

class Impl : Base() {
    override fun createModifier(
        // comment
    ): Modifier = Modifier

    companion object {
        fun fromCompanion(): Modifier = Modifier
    }
}

interface Factory {
    fun make(): Modifier
}

object Holder {
    fun inObject(): Modifier = Modifier
}

fun outer() {
    fun local(): Modifier = Modifier
    val anon = fun(): Modifier = Modifier
    val obj = object {
        fun inLiteral(): Modifier = Modifier
    }
}

val noGetter: Modifier = Modifier

val withGetter: Modifier
    get() = Modifier

val Modifier.extensionGetter: Modifier
    get() = this

val ColumnScope.wrongExtensionGetter: Modifier
    get() = Modifier

var mutable: Modifier
    get() = Modifier
    set(value) {}

class Props {
    val member: Modifier
        get() = Modifier
}

val getterTyped
    get(): Modifier = Modifier

fun `backticked name`(): Modifier = Modifier
