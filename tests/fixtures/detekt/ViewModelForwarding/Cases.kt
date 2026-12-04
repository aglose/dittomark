package fixtures.viewmodelforwarding

import androidx.compose.runtime.Composable

// From the original's tests.
@Composable
override fun Content() {
    val viewModel = weaverViewModel<MyVM>()
    AnotherComposable(viewModel)
}

interface MyInterface {
    @Composable
    fun Content(viewModel: MyViewModel) {
        AnotherComposable(viewModel)
    }
}

@Composable
fun MyComposable(viewModel: MyViewModel = weaverViewModel()) {
    val state by viewModel.watchAsState()
    AnotherComposable(state, onAvatarClicked = { viewModel(AvatarClickedIntent) })
}

@Composable
fun Forwarded(viewModel: MyViewModel) {
    AnotherComposable(viewModel)
}

@Composable
fun Forwarded2(viewModel: MyViewModel) {
    Row {
        AnotherComposable(viewModel)
    }
}

@Composable
fun Forwarded3(viewModel: MyViewModel) {
    AnotherComposable(vm = viewModel)
}

// Scope functions: `this` / `it` count when the call is directly in the scope function's lambda.
@Composable
fun Scopes(viewModel: MyViewModel) {
    with(viewModel) {
        AnotherComposable(this)
    }
    with(viewModel) {
        AnotherComposable(vm = this)
    }
    viewModel.apply {
        AnotherComposable(this)
    }
    viewModel.run {
        AnotherComposable(this)
    }
    viewModel.let {
        AnotherComposable(it)
    }
    viewModel.also {
        AnotherComposable(vm = it)
    }
    viewModel.run label@{
        AnotherComposable(this)
    }
    viewModel.let @Foo {
        AnotherComposable(it)
    }
    if (flag) viewModel.let { AnotherComposable(it) }
    viewModel.`let` {
        AnotherComposable(it)
    }
}

@Composable
fun ScopesNotReported(viewModel: MyViewModel, other: Other) {
    viewModel.also {
        Row {
            AnotherComposable(it)
        }
    }
    with(viewModel) {
        SomeComposable {
            AnotherComposable(this)
        }
    }
    with(viewModel) {
        AnotherComposable(it)
    }
    viewModel.let {
        AnotherComposable(this)
    }
    viewModel?.let {
        AnotherComposable(it)
    }
    viewModel.let { vm ->
        AnotherComposable(vm)
    }
    with(viewModel) {
        with(other) {
            AnotherComposable(this)
        }
    }
    run {
        AnotherComposable(this)
    }
    with(viewModel, { AnotherComposable(this) })
    viewModel.let {
        it.AnotherComposable(it)
    }
    viewModel.let {
        @Foo AnotherComposable(it)
    }
    viewModel.foo.let {
        AnotherComposable(it)
    }
    with(viewModel.foo) {
        AnotherComposable(this)
    }
    with(receiver = viewModel) {
        AnotherComposable(this)
    }
}

// Keys and effects.
@Composable
fun Keys(viewModel: MyViewModel) {
    key(viewModel) { }
    val x = remember(viewModel) { "ABC" }
    LaunchedEffect(viewModel) { }
    DisposableEffect(viewModel) { onDispose { } }
    KeyedEffect(viewModel) { }
    LifecycleStartEffect(viewModel) { onStopOrDispose { } }
}

// Argument shapes; one finding per forwarding argument.
@Composable
fun Arguments(viewModel: MyViewModel, presenter: HomePresenter, plain: ViewModel) {
    AnotherComposable(viewModel, viewModel)
    AnotherComposable(viewModel, presenter, plain)
    AnotherComposable(*viewModel)
    AnotherComposable((viewModel))
    AnotherComposable(`viewModel`)
    AnotherComposable(viewModel.state)
    AnotherComposable(viewModel::onClick)
    AnotherComposable(this@Arguments)
    AnotherComposable(viewModel) { }
    AnotherComposable { viewModel }
    anotherComposable(viewModel)
    foo.AnotherComposable(viewModel)
    Ärger(viewModel)
    (AnotherComposable)(viewModel)
    AnotherComposable<Int>(viewModel)
    val callback = { AnotherComposable(viewModel) }
    fun local() {
        AnotherComposable(viewModel)
    }
    class Local {
        fun member() = AnotherComposable(viewModel)
    }
}

// Types: the whole text against `.*ViewModel` / `.*Presenter`.
@Composable
fun Types(
    a: MyViewModel?,
    b: Lazy<MyViewModel>,
    c: @Stable MyViewModel,
    d: com.example.MyViewModel,
    e: MyViewModelImpl,
    f: () -> MyViewModel,
    `g`: MyViewModel,
    h: MyViewModel = viewModel(),
) {
    AnotherComposable(a)
    AnotherComposable(b)
    AnotherComposable(c)
    AnotherComposable(d)
    AnotherComposable(e)
    AnotherComposable(f)
    AnotherComposable(g)
    AnotherComposable(`g`)
    AnotherComposable(h)
}

// Not in the body; no parameters; expression bodies; not composable; expect/actual.
@Composable
fun DefaultValue(viewModel: MyViewModel, x: Int = Foo(viewModel)) {}

@Composable
fun NoParameters() {
    val viewModel: MyViewModel = viewModel()
    AnotherComposable(viewModel)
}

@Composable
fun ExpressionBody(viewModel: MyViewModel) = AnotherComposable(viewModel)

fun NotComposable(viewModel: MyViewModel) {
    AnotherComposable(viewModel)
}

@Composable
actual fun Actual(viewModel: MyViewModel) {
    AnotherComposable(viewModel)
}

// Nested composables: a call is checked against each function around it.
@Composable
fun Outer(viewModel: MyViewModel) {
    @Composable
    fun Inner(viewModel: MyViewModel) {
        AnotherComposable(viewModel)
    }
    @Composable
    fun Inner2(other: Int) {
        AnotherComposable(viewModel)
    }
}

class Holder {
    @Composable
    constructor(viewModel: MyViewModel) {
        AnotherComposable(viewModel)
    }
}

@Composable
@Suppress("ViewModelForwarding")
fun Suppressed(viewModel: MyViewModel) {
    AnotherComposable(viewModel)
}
