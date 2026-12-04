// passes when a shadowed then-chain in the same lambda block does not inflate the reuse count

@Composable
fun Something(modifier: Modifier = Modifier) {
    val rootModifier = modifier
    Column {
        Slot { modifier: Modifier ->
            Row(modifier = Modifier.then(modifier)) {}
            Box(modifier = rootModifier) {}
        }
    }
}
