// errors when a Composable has a modifier not named modifier

@Composable
fun Something1(m: Modifier) {}
@Composable
fun Something2(m: Modifier, m2: Modifier) {}
