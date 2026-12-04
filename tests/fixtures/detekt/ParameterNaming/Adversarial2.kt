package p

@Composable fun A1(@Suppress("ParameterNaming") onClicked: () -> Unit) {}
@Composable fun A2(@Suppress("Compose:ParameterNaming") onClicked: () -> Unit) {}
@Composable fun A3(@Suppress("detekt:ParameterNaming") onClicked: () -> Unit) {}
@Composable fun A4(@Suppress("detekt.ParameterNaming") onClicked: () -> Unit) {}
@Composable fun A5(@Suppress("compose:parameter-naming") onClicked: () -> Unit) {}
@Composable fun A6(@Suppress("Compose") onClicked: () -> Unit) {}
@Composable fun A7(@Suppress("all") onClicked: () -> Unit) {}
@Suppress("UnstableCollections") @Composable fun A8(a: List<Int>) {}
@Composable fun A9(@Suppress("UnstableCollections") a: List<Int>) {}
@Composable fun A10(a: @Suppress("UnstableCollections") List<Int>) {}
@Preview @Composable public private fun V1() {}
@Preview @Composable private public fun V2() {}
@Preview @Composable protected internal fun V3() {}
@Preview @Composable internal public fun V4() {}
@Preview @Composable public protected fun V5() {}
@Composable fun R1() { @Suppress("RememberMissing") val x = mutableStateOf(1) }
@Composable fun R2() { val x = @Suppress("RememberMissing") mutableStateOf(1) }
@Composable fun R3() { @Suppress("ViewModelInjection") val vm = viewModel() }
