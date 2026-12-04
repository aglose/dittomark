// make sure to not report twice the same composable

@Composable
fun Something() {
    Text("Hi")
    Text("Hola")
    Something2()
}
@Composable
fun Something2() {
    Text("Alo")
}
