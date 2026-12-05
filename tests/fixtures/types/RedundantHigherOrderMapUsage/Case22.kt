package c22

fun f(l: List<Int>) {
    l.map {
        if (it > 1) return@map it
        it
    }
    l.map { x ->
        if (x > 1) return@map x
        if (x > 2) return@map 3
        x
    }
    l.map outer@{ x ->
        if (x > 1) return@outer x
        x
    }
    l.map outer@{ x ->
        if (x > 1) return@map x
        x
    }
}
