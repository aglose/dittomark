// errors when outer modifier alias is passed alongside a shadowed modifier in a multi-arg call

@Composable
fun Something(modifier: Modifier) {
    val rootModifier = modifier
    Column(modifier = rootModifier) {
        Slot { modifier: Modifier ->
            Child(modifier = rootModifier, extra = modifier)
        }
    }
}
