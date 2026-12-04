// errors when modifier alias is reused even when combined with a shadowed modifier in then

@Composable
fun Something(modifier: Modifier) {
    val rootModifier = modifier
    Column(modifier = rootModifier) {
        Slot { modifier: Modifier ->
            Row(modifier = rootModifier.then(modifier)) {}
        }
    }
}
