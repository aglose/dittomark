package app.other

fun buildList(block: () -> Unit) {}

fun shadowed() {
    buildList { }
}
