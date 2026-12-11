package androidx.compose.runtime

import kotlin.reflect.KProperty

@Target(
    AnnotationTarget.FUNCTION,
    AnnotationTarget.TYPE,
    AnnotationTarget.TYPE_PARAMETER,
    AnnotationTarget.PROPERTY_GETTER,
)
annotation class Composable

@Composable
fun <T> remember(calculation: () -> T): T = calculation()

@Composable
inline fun <T> remember(key1: Any?, crossinline calculation: () -> T): T = calculation()

@Composable
fun <T> remember(vararg keys: Any?, calculation: () -> T): T = calculation()

interface State<out T> {
    val value: T
}

interface MutableState<T> : State<T> {
    override var value: T
}

fun <T> mutableStateOf(value: T): MutableState<T> = TODO()

@Composable
fun <T> rememberUpdatedState(newValue: T): State<T> = TODO()

operator fun <T> State<T>.getValue(thisObj: Any?, property: KProperty<*>): T = value

operator fun <T> MutableState<T>.setValue(thisObj: Any?, property: KProperty<*>, value: T) {
}
