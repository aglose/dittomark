package extra

// Two composables named Twice: the one found last breadth-first is the one the refinement uses.
class Holder {
    @Composable
    fun Twice() {
        Text("a")
    }
}

@Composable
fun Twice() {
    Text("a")
    Text("b")
}

@Composable
fun UsesTwice() {
    Twice()
    Text("c")
}

@Composable
fun UsesTwiceTwice() {
    Twice()
    Twice()
}
