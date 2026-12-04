package adv2

@Composable
fun Suppressed(@Suppress("ContentSlotReused") content: @Composable () -> Unit) {
    content()
    content()
}

typealias Slot = @Composable () -> Unit

@Composable
fun AliasSlot(content: Slot) {
    if (x) content() else content()
}

@Composable
fun NullableAliasSlot(content: Slot?) {
    content?.invoke()
    content?.invoke()
}
