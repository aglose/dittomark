package adv2

@Suppress("ContentEmitterReturningValues")
@Composable
fun Suppressed(): Int {
    Text("a")
    return 1
}

class Holder {
    /** doc */
    @Composable
    constructor() {
        Text("a")
    }
}

enum class E(val f: Any) {
    A(@Composable fun(): Int { Text("a"); return 1 }),
}

@Composable
fun `Spaced Name`(): Int {
    Text("a")
    return 1
}

@Composable
fun CallsSpaced(): Int {
    `Spaced Name`()
    return 1
}
