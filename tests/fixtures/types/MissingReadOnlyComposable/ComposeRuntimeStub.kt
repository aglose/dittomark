@file:Suppress("UnnecessaryComposable", "MissingReadOnlyComposable", "InvalidReadOnlyComposable", "VarsWithoutStateBacking")

package androidx.compose.runtime

import kotlinx.coroutines.CoroutineScope

// A stand-in for the parts of compose-runtime the cases use, as compose-rules' tests fake it
// (AnalysisApiTestExtensions.kt), in the real package.

@Target(
    AnnotationTarget.FUNCTION,
    AnnotationTarget.TYPE,
    AnnotationTarget.TYPE_PARAMETER,
    AnnotationTarget.PROPERTY_GETTER
)
annotation class Composable

@Target(AnnotationTarget.FUNCTION, AnnotationTarget.PROPERTY_GETTER)
annotation class ReadOnlyComposable

@Composable
fun <T> remember(vararg keys: Any?, calculation: () -> T): T = calculation()

@Composable
fun <T> remember(calculation: () -> T): T = calculation()

@Composable
fun LaunchedEffect(key1: Any?, block: suspend CoroutineScope.() -> Unit) = Unit

@Composable
fun SideEffect(effect: () -> Unit) = Unit

interface State<T> {
    val value: T
}

interface MutableState<T> : State<T> {
    override var value: T
}

interface IntState : State<Int> {
    val intValue: Int
    override val value: Int get() = intValue
}

interface MutableIntState : IntState, MutableState<Int> {
    override var intValue: Int
    override var value: Int
        get() = intValue
        set(value) {
            intValue = value
        }
}

interface LongState : State<Long> {
    val longValue: Long
    override val value: Long get() = longValue
}

interface MutableLongState : LongState, MutableState<Long> {
    override var longValue: Long
    override var value: Long
        get() = longValue
        set(value) {
            longValue = value
        }
}

interface FloatState : State<Float> {
    val floatValue: Float
    override val value: Float get() = floatValue
}

interface MutableFloatState : FloatState, MutableState<Float> {
    override var floatValue: Float
    override var value: Float
        get() = floatValue
        set(value) {
            floatValue = value
        }
}

interface DoubleState : State<Double> {
    val doubleValue: Double
    override val value: Double get() = doubleValue
}

interface MutableDoubleState : DoubleState, MutableState<Double> {
    override var doubleValue: Double
    override var value: Double
        get() = doubleValue
        set(value) {
            doubleValue = value
        }
}

@Composable
fun <T> rememberUpdatedState(newValue: T): State<T> = object : State<T> {
    override val value: T get() = newValue
}

@Composable
operator fun <T> State<T>.getValue(thisRef: Any?, property: kotlin.reflect.KProperty<*>): T = value

operator fun <T> MutableState<T>.setValue(thisRef: Any?, property: kotlin.reflect.KProperty<*>, value: T) {
    this.value = value
}

open class CompositionLocal<T>(val current: T)

class ProvidableCompositionLocal<T>(current: T) : CompositionLocal<T>(current)

fun <T> compositionLocalOf(defaultFactory: () -> T): ProvidableCompositionLocal<T> =
    ProvidableCompositionLocal(defaultFactory())
