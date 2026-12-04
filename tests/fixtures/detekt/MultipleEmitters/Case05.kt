// errors when a Composable function has more than one UI emitter at the top level

@Composable
fun Something() {
    Text("Hi")
    Text("Hola")
}
@Composable
fun Something() {
    Spacer()
    Text("Hola")
}
@Composable
fun Something(title: String?, subtitle: String?) {
    title?.let { Text(title) }
    subtitle?.let { Text(subtitle) }
}
@Composable
fun Something(title: String?, subtitle: String?) {
    with(title) { Text(this) }
    with(subtitle) { Text(this) }
}
