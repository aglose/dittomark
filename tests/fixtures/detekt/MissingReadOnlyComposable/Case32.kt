// does not report read only usage with custom equals

$STRING_RESOURCE

class Token(val id: Int) {
    override fun equals(other: Any?): Boolean = other is Token && other.id == id

    override fun hashCode(): Int = id
}

@Composable
fun Example(token: Token, other: Token): String =
    if (token == other) stringResource(1) else stringResource(2)
