// autocorrects by adding a default value that keeps the Modifier type reference intact

@Composable
fun Something(modifier: Modifier = Modifier, title: String) { }
