package cases

fun loops(list: List<Int>, pairs: List<Pair<Int, Int>>) {
    for (i in list) {}
    for (i in list) {
    }
    for (i in list) { // c
    }
    for (i in list) { /* c */ }
    for (i in list) { println(i) }
    for (i in list) println(i)
    for (i in list);
    for (i in list) ;
    for (i in list) { ; }
    for (i in list) {{}}
    for (i in list) for (j in list) {}
    outer@ for (i in list) {}
    for ((a, b) in pairs) {}
    for (i in list)
    {
    }

    while (true) {}
    while (true) {
    }
    while (true) { // c
    }
    while (true) { /* c */ }
    while (true) { println() }
    while (true) println()
    while (true);
    while (true) ;
    while (true) { ; }
    while (true) while (false) {}
    inner@ while (true) {}
    while (true)
    {
    }

    do {} while (true)
    do {
    } while (true)
    do { // c
    } while (true)
    do { /* c */ } while (true)
    do { println() } while (true)
    do println() while (true)
    do while (true)
    do { ; } while (true)
    do { do {} while (false) } while (true)
    again@ do {} while (true)
    do
    {
    }
    while (true)

    val lambda = { for (i in list) {}; while (true) {}; do {} while (true) }
}
