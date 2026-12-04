package p

@Composable
fun A(
    onContexted: context(Int) () -> Unit,
    onParened: (@Composable () -> Unit),
    onDoubleParened: ((() -> Unit)),
    onNullParened: ((() -> Unit))?,
    onSuspendNull: (suspend () -> Unit)?,
    onIntersected: T & Any,
    onStarred: List<*>,
    onAnnotatedNull: @Ann (() -> Unit)?,
    onFunInGeneric: Array<() -> Unit>,
)
