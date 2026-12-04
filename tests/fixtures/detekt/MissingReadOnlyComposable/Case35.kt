// does not report read only usage with non read only composable call

$STRING_RESOURCE

@Composable
fun Text(text: String) {
}

@Composable
fun Example() {
    Text(stringResource(1))
}
