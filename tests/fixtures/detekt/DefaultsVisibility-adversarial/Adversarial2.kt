package adv2

@Suppress("DefaultsVisibility")
private object SuppressedDefaults

@Composable
fun Suppressed() {
    SuppressedDefaults
}

enum class Entries {
    @Suppress("x") private EntryDefaults,
}

@Composable
fun Entry() {
    EntryDefaults
}

private data class DataDefaults(val x: Int)

@Composable
fun Data(x: DataDefaults = DataDefaults(1)) {}

private interface IfaceDefaults

@Composable
fun Iface(x: IfaceDefaults) {
    val y: IfaceDefaults? = null
}

private object WhenDefaults

@Composable
fun When(x: Any) {
    when (x) {
        is WhenDefaults -> {}
    }
}

private object 😀Defaults

@Composable
fun 😀() {
    😀Defaults
}
