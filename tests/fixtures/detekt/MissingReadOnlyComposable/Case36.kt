// does not report read only usage with remember

$STRING_RESOURCE

@Composable
fun Example(): String {
    val prefix = remember { "prefix" }
    return prefix + stringResource(1)
}
