// does not report read only usage inside non inline library lambda

$STRING_RESOURCE

@Composable
fun Example(): Pair<String, Lazy<Int>> = stringResource(1) to lazy { 1 }
