// reports read only usage with elvis operator

$STRING_RESOURCE

@Composable
fun Example(value: String?): String = value ?: stringResource(1)
