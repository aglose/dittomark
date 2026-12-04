package extra2

@Composable
fun Thing() {
    Text("a")
}

class H {
    @Composable
    fun Thing() {
        foo()
    }
}

@Composable
fun UsesThing() {
    Thing()
    Text("x")
}

@Composable
fun Other() {
    foo()
}

@Composable
fun UsesOther() {
    Other()
    Text("x")
}

object O {
    @Composable
    fun Other() {
        Text("y")
    }
}
