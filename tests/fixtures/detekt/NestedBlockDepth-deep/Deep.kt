package fixtures.nestedblockdepth.deep

// allowedDepth is 18: more levels than the inline part of lintel's stack holds.

fun depth18(a: Boolean, l: List<Int>) {
    for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { println() } } } } } } finally {} } } } while (a) } } } } } } finally {} } } } while (a) } }
}

fun depth19(a: Boolean, l: List<Int>) {
    while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { println() } } } } } } finally {} } } } while (a) } } } } } } finally {} } } } while (a) } } }
}

fun siblings(a: Boolean, l: List<Int>) {
    if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { if (a) { println() }; if (a) { println() } } } } } } } finally {} } } } while (a) } } } } } } finally {} } } } while (a) }
    do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { for (i in l) { if (a) { println() } }; for (i in l) { if (a) { println() } } } } } } } } finally {} } } } while (a) } } } } } } finally {} } } } while (a)
}

fun popThenDeeper(a: Boolean, l: List<Int>) {
    l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { while (a) { for (i in l) { if (a) { println() } } }; when { a -> { while (a) { for (i in l) { if (a) { println() } } } } } } } } } } } finally {} } } } while (a) } } } } } } finally {} } }
}

fun popThenTooDeep(a: Boolean, l: List<Int>) {
    l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { while (a) { for (i in l) { if (a) { println() } } }; when { a -> { while (a) { for (i in l) { if (a) { println() } } } } }; while (a) { for (i in l) { if (a) { println() } } } } } } } } } finally {} } } } while (a) } } } } } } finally {} } }
}

fun elseIfChain(a: Boolean, l: List<Int>) {
    if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { do { l.forEach { run { try { when { a -> { while (a) { for (i in l) { if (a) { if (a) 1 else if (a) 2 else if (a) { if (a) 3 } else 4 } } } } } } finally {} } } } while (a) } } } } } } finally {} } } } while (a) }
}
