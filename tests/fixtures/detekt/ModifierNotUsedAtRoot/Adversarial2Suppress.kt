package p

@Suppress("ModifierMissing")
class Holder {
    @Composable
    fun A() { Text("a") }
}

@Composable
fun B(@Suppress("ModifierNaming") m: Modifier = Modifier) {}

@Suppress("MultipleEmitters")
@Composable
fun C(modifier: Modifier = Modifier) { Text("a"); Text("b") }

@Composable
fun D(modifier: Modifier = Modifier) {
    Column {
        @Suppress("ModifierNotUsedAtRoot", "ModifierReused")
        Text("a", modifier)
        Text("b", modifier)
    }
}

fun e() {
    @Suppress("MutableStateAutoboxing")
    val x = mutableStateOf(1)
    val y = @Suppress("MutableStateAutoboxing") mutableStateOf(2)
}

@Suppress("compose:modifier-missing-check")
@Composable
fun F() { Text("a") }

@Suppress("ComposeModifierMissing")
@Composable
fun G() { Text("a") }
