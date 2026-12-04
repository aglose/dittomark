// errors when outer modifier alias is in then arg and shadowed modifier is chain receiver

@Composable
fun Something(modifier: Modifier) {
    val rootModifier = modifier
    Column(modifier = rootModifier) {
        Slot { modifier: Modifier ->
            Row(modifier = modifier.then(rootModifier)) {}
        }
    }
}
