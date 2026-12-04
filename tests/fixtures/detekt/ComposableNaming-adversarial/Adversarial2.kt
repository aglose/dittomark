package adv2

@Composable
fun `𝔄bc`(): Int {
    return 1
}

@Composable
fun `𝔞bc`() {}

class lowerHost {
    @Suppress("ComposableNaming")
    @Composable
    constructor(x: Int) {}
}

@file:Suppress("Unrelated")

fun host() {
    val x = @Suppress("ComposableNaming") @Composable fun() {}
}

class Wrapper {
    /* block */ @Composable fun lowerAfterBlock() {}

    @Composable fun lowerAfterTrailing() {} // trailing
    @Composable fun lowerNext() {}
}
