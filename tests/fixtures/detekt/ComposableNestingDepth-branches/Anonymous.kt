package a

val deep = @Composable @Other fun() {
    Column { Box { Card { Text("a") } } }
}

fun f() {
    foo(@Composable fun() { Column { Box { Card { Text("a") } } } })
}
