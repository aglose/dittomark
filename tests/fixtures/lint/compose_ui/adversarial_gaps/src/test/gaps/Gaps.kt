package test.gaps

// Cases where lint's answer needs types lintel does not have: lint reports, lintel does not.

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.intl.Locale

typealias M = Modifier

class MyModifier : Modifier.Element

// The first parameter whose type is a Modifier subtype is the one lint checks.
@Composable
fun SubtypeFirst(element: Modifier.Element, mod: Modifier = Modifier) {}

@Composable
fun CustomFirst(custom: MyModifier, mod: Modifier = Modifier) {}

@Composable
fun AliasFirst(m: M, mod: Modifier = Modifier) {}

@Composable
fun AliasOnly(mod: M = Modifier) {}

@Composable
fun NullableSubtype(element: Modifier.Element?, mod: Modifier = Modifier) {}

// The return type is inferred.
@Composable
fun ExprBody(mod: Modifier) = Unit

val inferred get() = Modifier

val NON_CONST = "en_US"

object Tags {
    const val IN_OBJECT = "en_US"
}

// lint's evaluator follows non-const values and more operators.
fun locales() {
    Locale(NON_CONST)
    Locale(Tags.IN_OBJECT)
    val local = "en_US"
    Locale(local)
    Locale("en_" + 1)
    Locale("en" + '_')
    Locale("en_US" as String)
}

// Inside a lambda: whether it is composable (or inlined) takes the call resolved.
@Composable
fun locale() {
    run { java.util.Locale.getDefault() }
}
