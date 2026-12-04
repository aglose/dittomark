package fixtures.viewmodelforwarding

import androidx.compose.runtime.Composable

// From the original's tests, with its options.
@Composable
fun MyComposable(viewModel: MyViewComponent) {
    AnotherComposable(viewModel)
}

@Composable
fun MyComposable2(viewModel: MyStateHolder) {
    AnotherComposable(viewModel)
}

@Composable
fun Allowlisted(viewModel: MyViewModel) {
    AnotherComposableContent(viewModel)
    Row {
        AnotherComposableContent(viewModel)
    }
    AnotherComposableContent(vm = viewModel)
    Allowed42(viewModel)
    Allowed(viewModel)
    AnotherComposable(viewModel)
}

@Composable
fun AllowedType(viewModel: PotatoViewModel, other: PotatoViewModels) {
    AnotherComposable(viewModel)
    Row {
        AnotherComposable(viewModel)
    }
    with(viewModel) { AnotherComposable(vm = this) }
    AnotherComposable(other)
}

@Composable
fun Defaults(viewModel: MyViewModel, presenter: MyPresenter, component: Component, holder: StateHolderX) {
    AnotherComposable(viewModel, presenter, component, holder)
}
