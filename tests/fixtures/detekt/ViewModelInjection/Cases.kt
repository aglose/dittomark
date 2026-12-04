package fixtures.viewmodelinjection

import androidx.compose.runtime.Composable

// From the original's tests: default parameters are fine; overrides are ignored.
@Composable
fun MyComposable(
    modifier: Modifier,
    viewModel: MyVM = viewModel(),
    viewModel2: MyVM = hiltViewModel(),
) { }

@Composable
override fun Content() {
    val viewModel = viewModel<MyVM>()
}

@Composable
fun MyComposable(modifier: Modifier) {
    val viewModel = viewModel<MyVM>()
}

@Composable
fun MyComposableNoParams() {
    val viewModel: MyVM = weaverViewModel()
}

@Composable
fun MyComposableTrailingLambda(block: () -> Unit) {
    val viewModel: MyVM = hiltViewModel()
}

@Composable
fun Navigation(modifier: Modifier) {
    NavHost() {
        composable("bleh") {
            val viewModel = viewModel<MyVM>()
        }
    }
    navigation {
        val viewModel = injectedViewModel<MyVM>()
    }
}

@Composable
fun Branches(modifier: Modifier) {
    if (blah) {
        val viewModel = mavericksViewModel<MyVM>()
    } else {
        val viewModel: MyOtherVM = tangleViewModel()
    }
}

// Every default factory; the callee's text must be the name exactly.
@Composable
fun Factories() {
    val a = viewModel<A>()
    val b = weaverViewModel<B>()
    val c = hiltViewModel<C>()
    val d = injectedViewModel<D>()
    val e = mavericksViewModel<E>()
    val f = tangleViewModel<F>()
    val g = metroViewModel<G>()
    val h = anvilViewModel<H>()
    val i = koinViewModel<I>()
    val j = androidx.lifecycle.viewmodel.compose.viewModel<J>()
    val k by viewModels<K>()
    val l by viewModel<L>()
    val m = viewModel<M>().also { }
    val n = (viewModel<N>())
    val o = ViewModel<O>()
    val p = bananaViewModel<P>()
    var q = viewModel<Q>()
    lateinit var r: R
    val (s, t) = viewModel<S>()
    val u: U
        get() = viewModel()
}

// Any property in the body: nested lambdas, functions and classes; reported once per
// composable function around it.
@Composable
fun Nested() {
    LazyColumn {
        item { val a = viewModel<A>() }
    }
    fun local() {
        val b = viewModel<B>()
    }
    val c = object {
        val d = viewModel<D>()
    }
    @Composable
    fun Inner() {
        val e = viewModel<E>()
    }
    Box {
        composable {
            @Composable
            fun InNavigation() {
                val f = viewModel<F>()
            }
        }
    }
}

interface MyInterface {
    @Composable
    fun Content() {
        val viewModel = viewModel<MyVM>()
    }
}

class Holder {
    @Composable
    constructor() {
        val viewModel = viewModel<MyVM>()
    }

    @Composable
    fun Member() = run { val viewModel = viewModel<MyVM>() }
}

fun NotComposable() {
    val viewModel = viewModel<MyVM>()
}

@Composable
actual fun Actual() {
    val viewModel = viewModel<MyVM>()
}

@Composable
fun Documented() {
    /** Doc. */
    val viewModel = viewModel<MyVM>()

    // Comment.
    @Suppress("x") val `vm` = viewModel<MyVM>()
}

@Composable
@Suppress("ViewModelInjection")
fun Suppressed() {
    val viewModel = viewModel<MyVM>()
}
