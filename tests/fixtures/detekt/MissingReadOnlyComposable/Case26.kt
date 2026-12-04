// reports read only usage inside let with library call on the result

$STRING_RESOURCE

@Composable
fun Example(value: String?): String = value?.let { stringResource(1) }.orEmpty()
