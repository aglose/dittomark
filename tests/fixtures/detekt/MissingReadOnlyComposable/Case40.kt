// does not report read only usage with non read only composable operator

$STRING_RESOURCE

class Label(val text: String)

@Composable
operator fun Label.plus(other: String): Label = Label(text + other)

@Composable
fun Example(label: Label): Label = label + stringResource(1)
