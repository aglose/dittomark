package fixtures.parameternaming

import androidx.compose.runtime.Composable

// From the original's tests: past tense lambdas are reported, at the parameter's name.
@Composable
fun A(onClicked: () -> Boolean) { }

@Composable
fun B(onWrote: () -> Boolean) { }

// Not starting with `on`: never reported.
@Composable
fun C(blehWrote: () -> Unit, mehChanged: () -> Unit, potatoed: Potato) {}

// Present tense, verbs ending in -ed in the present, and the Compose exceptions.
@Composable
fun D(
    onClick: () -> Unit,
    onValueChange: (Int) -> Unit,
    onWrite: () -> Unit,
    onEmbed: () -> Unit,
    onFeed: () -> Unit,
    onSucceed: () -> Unit,
    onDone: () -> Unit,
    onFocusChanged: () -> Unit,
    onPlaced: (LayoutCoordinates) -> Unit,
    onValueChangeFinished: () -> Unit,
    onLeft: () -> Unit,
    onBed: () -> Unit,
) {}

// Suffixes are case-sensitive: "ed" lower case, the verb lists capitalized.
@Composable
fun E(
    onNeeded: () -> Unit,
    onBuilt: () -> Unit,
    onbuilt: () -> Unit,
    onED: () -> Unit,
    onShredded: () -> Unit,
    onUpdatedRead: () -> Unit,
    onShowed: () -> Unit,
    on: () -> Unit,
    onWound: () -> Unit,
) {}

// Type shapes: nullable, parenthesized, annotated, suspend, receiver function types.
@Composable
fun F(
    onOpened: (() -> Unit)?,
    onClosed: @Composable () -> Unit,
    onMoved: suspend (Int) -> Unit,
    onScrolled: Int.() -> Unit,
    onDragged: ((Float) -> Unit),
    onFlung: Int,
    onSwiped: Function0<Unit>,
    onTapped: String?,
    onHidden: dynamic,
) {}

// User types are lambdas when the file declares them as `fun interface`s or as type aliases of
// lambda types; aliases are taken in the order a breadth-first walk meets them.
fun interface Callback {
    fun invoke()
}

interface NotFun {
    fun invoke()
}

class Holder {
    fun interface NestedCallback {
        fun invoke()
    }

    typealias Inner = LateAlias
}

typealias Early = () -> Unit
typealias EarlyNullable = Early?
typealias ForwardRef = LateAlias
typealias LateAlias = (Int) -> Unit
typealias NotLambda = String

@Composable
fun G(
    onPressed: Callback,
    onReleased: NotFun,
    onEntered: Holder.NestedCallback,
    onExited: Early,
    onSelected: EarlyNullable,
    onDeselected: ForwardRef,
    onChecked: LateAlias,
    onUnchecked: NotLambda,
    onToggled: Holder.Inner,
    onExpanded: Callback?,
) {}

// Only composables; the annotation is matched by its text.
fun H(onClicked: () -> Unit) {}

@androidx.compose.runtime.Composable
fun I(onClicked: () -> Unit) {}

@[Composable]
fun J(onClicked: () -> Unit) {}

@Composable()
fun K(onClicked: () -> Unit) {}

class L {
    @Composable
    fun Member(onClicked: () -> Unit) {
        @Composable
        fun Local(onSaved: () -> Unit) {}
    }
}

class M @Composable constructor(onClicked: () -> Unit, val onLoaded: () -> Unit)

class N {
    @Composable
    constructor(onClicked: () -> Unit)
}

// Backticks, annotations and comments before the name; the finding is at the name.
@Composable
fun O(
    `onClicked`: () -> Unit,
    @Suppress("x") onRemoved: () -> Unit,
    /** Doc. */
    onAdded: () -> Unit,
    // A comment.
    onRenamed: () -> Unit,
    vararg onSorted: () -> Unit,
) {}

@Composable
fun P(onFiltered: () -> Unit = {}, onReset: () -> Unit = { println() }) {}

val anonymous = @Composable fun(onClicked: () -> Unit) {}

@Composable
@Suppress("ParameterNaming")
fun Q(onClicked: () -> Unit) {}
