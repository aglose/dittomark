package c30

fun f(l: List<Int>) {
    l.map { i ->
        i
    }
    l.map { it
    }
    l.map {
        // comment
        it
    }
    l.map { it; }
    l.map {
        ;it
    }
}
