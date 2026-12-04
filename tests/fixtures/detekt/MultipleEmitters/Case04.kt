// passes when the composable has a context parameter

context(columnScope: ColumnScope)
@Composable
fun Something() {
    Text("Hi")
    Text("Hola")
}
context(rowScope: RowScope)
@Composable
fun Something() {
    Spacer()
    Text("Hola")
}
