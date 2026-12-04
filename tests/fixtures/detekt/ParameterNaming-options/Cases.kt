package fixtures.parameternaming

import androidx.compose.runtime.Composable

// From the original's tests, with `treatAsLambda` and `allowedLambdaParameterNames` set.
@Composable
fun A(onPotatoed: Potato) { }

@Composable
fun B(onSizeChanged: (Int) -> Unit, onGloballyPositioned: () -> Unit, onDragged: () -> Unit) {}

@Composable
fun C(onTomatoed: Tomato?, onCarroted: veg.Carrot, onLeeked: Leek, onBeeted: Beet) {}

typealias Wrapped = Potato

@Composable
fun D(onWrapped: Wrapped, onSaved: (Int) -> Unit) {}
