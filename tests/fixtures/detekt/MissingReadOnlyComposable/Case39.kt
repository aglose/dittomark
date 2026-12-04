// does not report read only usage with local var mutation

$STRING_RESOURCE

@Composable
fun Example(): String {
    var text = stringResource(1)
    text = text.trim()
    return text
}
