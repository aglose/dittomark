package com.example

import androidx.compose.runtime.Composable

// Returns Unit (no type written, block body): the name starts with an uppercase letter.
@Composable
fun lowerUnit() {}

@Composable
fun UpperUnit() {}

// Returns a value: the name starts with a lowercase letter.
@Composable
fun UpperInt(): Int = 1

@Composable
fun lowerInt(): Int {
    return 1
}

// Unit written out, qualified, nullable.
@Composable
fun UpperExplicitUnit(): Unit {}

@Composable
fun lowerExplicitUnit(): Unit {}

@Composable
fun lowerKotlinUnit(): kotlin.Unit {}

@Composable
fun UpperKotlinUnit(): kotlin.Unit {}

@Composable
fun UpperNullableUnit(): Unit? = null

@Composable
fun lowerNullableUnit(): Unit? = null

@Composable
fun lowerExpressionBodyTyped(): Unit = UpperUnit()

@Composable
fun UpperExpressionBodyTyped(): Unit = UpperUnit()

// Other return types.
@Composable
fun <T> UpperGeneric(t: T): T = t

@Composable
fun <T> lowerGeneric(t: T): T = t

@Composable
fun UpperNothing(): Nothing = throw IllegalStateException()

@Composable
fun UpperAny(): Any = Unit

@Composable
fun UpperNullable(): String? = null

@Composable
fun lowerFunctionType(): () -> Unit = {}

@Composable
fun UpperFunctionType(): () -> Unit = {}

@Composable
fun UpperList(): List<Unit> = emptyList()

@Composable
fun UpperQualified(): kotlin.collections.List<Int> = emptyList()

@Composable
fun UpperUnitInOtherPackage(): com.example.sub.Unit = com.example.sub.Unit()

// The first character decides, whatever it is.
@Composable
fun `backtick lower`() {}

@Composable
fun `Backtick Upper`(): Int = 2

@Composable
fun `Backtick Fine`() {}

@Composable
fun _underscore() {}

@Composable
fun _underscoreInt(): Int = 1

@Composable
fun Élan(): Int = 1

@Composable
fun élan() {}

@Composable
fun Ünit() {}

@Composable
fun 𝐁old() {}

@Composable
fun 𝐁oldInt(): Int = 1

@Composable
fun ǅungla(): Int = 1

// Receivers, type parameters and modifiers move the name, not the finding.
@Composable
fun String.extLower() {}

@Composable
fun <T : Any> T.genericExtLower() {}

@Composable
infix fun String.infixLower(x: Int) {}

@Composable
inline fun inlineLower(block: () -> Unit) {}

@Composable
internal fun InternalUpperInt(): Int = 1

// Operators cannot be renamed.
@Composable
operator fun String.invoke() {}

@Composable
operator fun String.Plus(other: String): Int = 1

// The annotation written in full, in a list, next to others.
@androidx.compose.runtime.Composable
fun fqLower() {}

@[Composable JvmName("listed")]
fun listedLower() {}

@Composable
@JvmName("renamed")
fun jvmNamedLower() {}

@Suppress("unused") @Composable fun suppressedOtherLower() {}

// Not composable.
fun notComposable() {}

fun NotComposableUpper(): Int = 1

@JvmName("x")
fun OnlyJvmName(): Int = 1
