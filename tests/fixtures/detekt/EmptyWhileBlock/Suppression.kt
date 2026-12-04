package cases3

fun f(a: Boolean) {
    @Suppress("EmptyElseBlock") if (a) {} else {}
    @Suppress("EmptyIfBlock") (if (a) {} else {})
    val x = @Suppress("EmptyIfBlock") if (a) {} else {}
    @Suppress("EmptyIfBlock") val y = if (a) {} else {}
    @Suppress("empty-blocks") while (a) {}
    @Suppress("detekt:EmptyForBlock") for (i in 0..1) {}
    @Suppress("detekt.EmptyForBlock") for (i in 0..1) {}
    @Suppress("all") for (i in 0..1) {}
    @Suppress("detekt:empty-blocks:EmptyForBlock") for (i in 0..1) {}
    run @Suppress("EmptyTryBlock") { try {} finally {} }
    listOf(1).map { @Suppress("EmptyWhileBlock") while (a) {} }
    when (a) { @Suppress("EmptyWhileBlock") true -> while (a) {} else -> {} }
    @SuppressWarnings("EmptyWhileBlock") while (a) {}
    @Suppress(names = ["EmptyWhileBlock"]) while (a) {}
    @Suppress("EmptyElseBlock") if (a) a;
}
@Suppress("EmptyClassBlock") class A {}
class B @Suppress("EmptyDefaultConstructor") constructor()
class C { @Suppress("EmptyClassBlock") companion object {} }
