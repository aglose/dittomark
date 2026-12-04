// passes when the composable is an extension function

@Composable
fun ColumnScope.Something() {
    Text("Hi")
    Text("Hola")
}
@Composable
fun RowScope.Something() {
    Spacer()
    Text("Hola")
}
