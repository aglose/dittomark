// errors when outer modifier alias is passed alongside a shadowed modifier in a multi-arg call

@Composable
fun Something(modifier: Modifier = Modifier) {
    val rootModifier = modifier
    Column {
        Slot { modifier: Modifier ->
            Child(modifier = rootModifier, extra = modifier)
        }
    }
}
