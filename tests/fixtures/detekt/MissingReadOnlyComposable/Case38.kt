// does not report read only usage with function type invocation

$STRING_RESOURCE

@Composable
fun Example(onRead: () -> Unit): String {
    onRead()
    return stringResource(1)
}
