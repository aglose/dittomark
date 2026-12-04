// Composables that return a type that is not Unit shouldn't be processed

@Composable
fun Something(): Int {
    Row {
    }
}
