package fixture

fun loops(l: List<Int>, a: Boolean) {
    for (x in l) println(x)
    for (x in l)
        println(x)
    for (x in l) { println(x) }
    for (x in l) println(
        x,
    )
    for (
        x in l
    ) println(x)
    while (a) println(1)
    while (a)
        println(1)
    while (a) {
        println(1)
    }
    do println(1) while (a)
    do
        println(1)
    while (a)
    do println(1)
    while (a)
    for (x in l) // comment
        println(x)
    for (x in l) /* c */ println(x)
    for (x in l) println("""
        raw
    """)
    outer@ for (x in l)
        for (y in l) println(y)
    while (a);
    for (x in l) if (a)
        println(x)
}
