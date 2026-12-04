package other

annotation class TraceRecomposition
annotation class Composable

@TraceRecomposition
fun OwnAnnotation() {}

@com.skydoves.compose.stability.runtime.TraceRecomposition
@Composable
fun OwnComposable() {}

@com.skydoves.compose.stability.runtime.TraceRecomposition
@androidx.compose.runtime.Composable
fun RealBoth() {}
