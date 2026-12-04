package fixtures.viewmodelinjection

import androidx.compose.runtime.Composable

// From the original's tests, with `viewModelFactories` set: the defaults stay.
@Composable
fun MyComposable(modifier: Modifier) {
    val a = bananaViewModel<MyVM>()
    val b: MyVM = potatoViewModel()
    val c = viewModel<MyVM>()
    val d = tomatoViewModel<MyVM>()
}

@Composable
fun MyComposable(
    viewModel: MyVM = bananaViewModel(),
) {
    NavHost() {
        composable("bleh") {
            val viewModel = potatoViewModel<MyVM>()
        }
    }
}
