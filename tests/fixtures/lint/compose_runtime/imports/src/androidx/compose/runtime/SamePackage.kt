package androidx.compose.runtime

// In the runtime's own package the names need no import.
@Composable
fun samePackageLower() {}

@Composable
fun SamePackageParams(body: @Composable () -> Unit, text: String) {}

val samePackageBad = compositionLocalOf { 0 }
val samePackageTyped: CompositionLocal<Int> = samePackageBad
