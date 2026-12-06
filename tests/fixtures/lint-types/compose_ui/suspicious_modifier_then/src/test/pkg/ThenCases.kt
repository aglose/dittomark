package test.pkg

import android.annotation.SuppressLint
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MyElement : Modifier.Element

fun Modifier.otherMod(): Modifier = this.padding(2.dp)

fun Modifier.badDirect(): Modifier = this.then(padding(1.dp))

fun Modifier.badImplicitThen(): Modifier = then(otherMod())

fun Modifier.badInIf(cond: Boolean): Modifier = this.then(if (cond) padding(1.dp) else Modifier)

fun Modifier.badInRun(): Modifier = this.then(run { padding(1.dp) })

fun Modifier.badInLet(): Modifier = this.then(let { Modifier })

class CustomMod : Modifier.Element {
    fun build(): Modifier = then(padding(1.dp))
}

fun Modifier.badNestedThen(): Modifier = this.then(Modifier.then(padding(1.dp)))

// Good cases
fun Modifier.goodExplicitModifier(): Modifier = this.then(Modifier.padding(1.dp))

fun Modifier.goodExplicitThis(): Modifier = this.then(this.padding(1.dp))

fun Modifier.goodInnerRun(): Modifier = this.then(Modifier.run { padding(1.dp) })

fun Modifier.goodInnerWith(): Modifier = this.then(with(Modifier) { padding(1.dp) })

fun Modifier.goodConstructor(): Modifier = this.then(MyElement())

fun Modifier.goodVar(other: Modifier): Modifier = this.then(other)

class NotAModifier {
    fun then(x: Modifier): Modifier = x
}

fun Modifier.goodCustomThen(n: NotAModifier): Modifier = n.then(padding(1.dp))

@Suppress("SuspiciousModifierThen")
fun Modifier.suppressedThen(): Modifier = this.then(padding(1.dp))

@SuppressLint("SuspiciousModifierThen")
fun Modifier.suppressedLintThen(): Modifier = this.then(padding(1.dp))
