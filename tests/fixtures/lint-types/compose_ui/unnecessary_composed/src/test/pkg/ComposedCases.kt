package test.pkg

import android.annotation.SuppressLint
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp

@Composable
fun myComposableHelper(): Int = 1

fun nonComposableHelper(): Int = 2

val myComposableProp: Int
    @Composable get() = 3

@get:Composable
val myGetComposableProp: Int
    get() = 4

val normalProp: Int
    get() = 5

fun Modifier.badEmpty(): Modifier = composed {
    this
}

fun Modifier.badWithPadding(): Modifier = this.composed {
    padding(1.dp)
}

fun Modifier.badWithInspector(): Modifier = composed(inspectorInfo = {}) {
    nonComposableHelper()
    val x = normalProp
    this
}

fun Modifier.badKeyed(): Modifier = composed(fullyQualifiedName = "test", key1 = 1) {
    this
}

fun Modifier.badNamedFactory(): Modifier = composed(factory = {
    this
})

fun Modifier.goodRemember(): Modifier = composed {
    val x = remember { 1 }
    this
}

fun Modifier.goodLocalContext(): Modifier = composed {
    val ctx = LocalContext.current
    this
}

fun Modifier.goodProjectComposableFun(): Modifier = composed {
    myComposableHelper()
    this
}

fun Modifier.goodProjectComposableProp(): Modifier = composed {
    val v = myComposableProp
    this
}

fun Modifier.goodProjectGetComposableProp(): Modifier = composed {
    val v = myGetComposableProp
    this
}

fun Modifier.composableLambdaParam(block: @Composable () -> Unit): Modifier = composed {
    block()
    this
}

fun Modifier.factoryVar(f: @Composable Modifier.() -> Modifier): Modifier = composed(factory = f)

@Suppress("UnnecessaryComposedModifier")
fun Modifier.suppressedComposed(): Modifier = composed {
    this
}

@SuppressLint("UnnecessaryComposedModifier")
fun Modifier.suppressedLintComposed(): Modifier = composed {
    this
}
