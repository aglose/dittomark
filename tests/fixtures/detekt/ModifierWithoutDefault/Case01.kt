// errors when a Composable has modifiers but without default values

@Composable
fun Something(modifier: Modifier) { }
@Composable
fun Something(modifier: Modifier = Modifier, modifier2: Modifier) { }
