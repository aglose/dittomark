// passes when the composable is a context receiver

context(ColumnScope)
@Composable
fun Something() {
    Text("Hi")
    Text("Hola")
}
context(ColumnScope)
@Composable
fun Something() {
    Spacer()
    Text("Hola")
}
