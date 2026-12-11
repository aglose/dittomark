// Issues 29, 37, 39: braces in a branch are a block unless they have parameters.
fun f(a: Boolean, x: Int) {
    val g = if (a) { x: Int -> x } else { (p, q) -> p }
    when (x) {
        1 -> { y: Int -> print(y) }
        2 -> { (y, z) -> print(y) }
        3 -> @Composable { g() }
        4 -> l@{ g() }
        5 -> l@ @A { }
        6 -> l1@ l2@ { }
        7 -> @A { -> }
        8 -> (@A { })
        else -> {}
    }
    if (a) @A { } else l@{ }
    for (i in 0..x) @A { }
    while (a) l@{ }
    do @A { } while (a)
}
