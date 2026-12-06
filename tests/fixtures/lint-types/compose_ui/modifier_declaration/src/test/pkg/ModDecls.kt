package test.pkg

import android.annotation.SuppressLint
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp

class MyModifier : Modifier.Element

class MyParentDataModifier : ParentDataModifier {
    override fun Density.modifyParentData(parentData: Any?): Any? = parentData
}

// --- ModifierFactoryReturnType ---

fun Modifier.badExplicitElement(): Modifier.Element = MyModifier()

fun Modifier.badExplicitSubclass(): MyModifier = MyModifier()

fun Modifier.badInferredSubclass() = MyModifier()

fun Modifier.badNullableSubclass(): MyModifier? = null

fun Modifier.badWithThis(): MyModifier {
    this.toString()
    return MyModifier()
}

fun badNoReceiverAndReturnType(): MyModifier = MyModifier()

fun badInferredNoReceiver() = Modifier.padding(1.dp)

val Modifier.badPropExplicit: MyModifier
    get() = MyModifier()

val Modifier.badPropGetterTyped
    get(): MyModifier = MyModifier()

val Modifier.badPropInferred
    get() = MyModifier()

// Excluded: ParentDataModifier, suspend, member property, var, val without getter, exact Modifier
fun Modifier.okParentData(): ParentDataModifier = MyParentDataModifier()
fun Modifier.okParentDataSub(): MyParentDataModifier = MyParentDataModifier()
fun okParentDataNoReceiver(): ParentDataModifier = MyParentDataModifier()
suspend fun Modifier.okSuspend(): MyModifier = MyModifier()
val okTopValNoGetter: MyModifier = MyModifier()
var Modifier.okTopVar: MyModifier
    get() = MyModifier()
    set(_) {}

class Holder {
    val memberProp: MyModifier
        get() = MyModifier()

    fun Modifier.memberBadReturn(): MyModifier {
        this.toString()
        return MyModifier()
    }

    companion object {
        @JvmStatic
        fun Modifier.jvmStaticBad(): MyModifier = MyModifier()
    }
}

interface ModIface {
    fun Modifier.abstractBadReturn(): MyModifier
    fun Modifier.abstractOk(): Modifier
}

// --- ModifierFactoryUnreferencedReceiver ---

fun Modifier.unusedDirect(): Modifier = Modifier

fun Modifier.unusedPadding(): Modifier = Modifier.padding(1.dp)

fun Modifier.unusedShadowedRun(): Modifier = Modifier.run {
    padding(1.dp)
}

fun Modifier.unusedShadowedWith(other: Modifier): Modifier = with(other) {
    padding(1.dp)
}

fun Modifier.unusedShadowedApply(): Modifier = Modifier.apply {
    then(Modifier)
}

class OuterMod : Modifier.Element {
    fun Modifier.unusedOuterThis(): Modifier = this@OuterMod
}

// Valid receiver usages
fun Modifier.usedExplicitThis(): Modifier = this.padding(1.dp)

fun Modifier.usedLabeledThis(): Modifier = "a".run {
    this@usedLabeledThis.padding(1.dp)
}

fun Modifier.usedImplicitThen(): Modifier = then(MyModifier())

fun Modifier.usedImplicitExtension(): Modifier = padding(1.dp)

fun Modifier.usedImplicitApply(): Modifier = apply { }

fun Modifier.usedImplicitLet(): Modifier = let { it }

fun Modifier.usedThroughUnrelatedReceiver(): Modifier = with("hello") {
    padding(1.dp)
}

fun Modifier.usedImplicitComposed(): Modifier = composed {
    this
}

// Top-level val property with Modifier receiver (test UAST KaNamedFunctionSymbol quirk!)
val Modifier.propUnused: Modifier
    get() = Modifier

val Modifier.propUsedThis: Modifier
    get() = this

val Modifier.propUsedImplicit: Modifier
    get() = padding(1.dp)

// Suppressions
@Suppress("ModifierFactoryReturnType", "ModifierFactoryUnreferencedReceiver")
fun Modifier.suppressedBoth(): MyModifier = MyModifier()

@SuppressLint("ModifierFactoryReturnType", "ModifierFactoryUnreferencedReceiver")
fun Modifier.suppressedLintBoth(): MyModifier = MyModifier()
