package cases3

fun f(a: Boolean) {
    @Suppress("empty-blocks:EmptyForBlock") for (i in 0..1) {}
    @Suppress("empty-blocks.EmptyForBlock") for (i in 0..1) {}
    @Suppress("detekt:empty-blocks:EmptyForBlock") for (i in 0..1) {}
    @Suppress("DETEKT:EmptyForBlock") for (i in 0..1) {}
    @Suppress("""EmptyForBlock""") for (i in 0..1) {}
    @Suppress(names = ["EmptyForBlock"]) for (i in 0..1) {}
    @Suppress(*["EmptyForBlock"]) for (i in 0..1) {}
    @Suppress("ALL") for (i in 0..1) {}
    @Suppress("All") for (i in 0..1) {}
    @Suppress("aLL") for (i in 0..1) {}
    @Suppress("Detekt.All") for (i in 0..1) {}
    @kotlin.Suppress("EmptyForBlock") for (i in 0..1) {}
    @Suppress(" EmptyForBlock") for (i in 0..1) {}
    @Suppress("x", "EmptyForBlock") for (i in 0..1) {}
}
