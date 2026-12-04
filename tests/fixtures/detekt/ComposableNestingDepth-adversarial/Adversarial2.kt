package adv2

val anon = /** doc */ @Composable fun() {
    Column { Row { Box { Card { Text("a") } } } }
}

class Holder {
    // comment
    @Composable
    constructor() {
        Column { Row { Box { Card { Text("a") } } } }
    }
}

@Suppress("ComposableNestingDepth")
@Composable
fun Suppressed() {
    Column { Row { Box { Card { Text("a") } } } }
}

enum class E(val f: Any) {
    A(@Composable fun() { Column { Row { Box { Card { Text("a") } } } } }),
}
