// reports read only usage with data class equality

$STRING_RESOURCE

data class Token(val id: Int)

@Composable
fun Example(token: Token, other: Token): String =
    if (token == other) stringResource(1) else stringResource(2)
