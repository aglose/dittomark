// reports read only usage with library binary operators

$STRING_RESOURCE

@Composable
fun Example(count: Int, other: String?): String =
    if (count > 0 && other != null) stringResource(1) + count else stringResource(2)
