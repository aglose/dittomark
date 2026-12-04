@Suppress("DefaultsVisibility")
internal object MyComposableDefaults
@Composable
fun MyComposable(someParam: Bleh = MyComposableDefaults.someParam) { }
