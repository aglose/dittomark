package c24

fun f(l: List<Int>, m: List<List<Int>>) {
    l.map {
        m.forEach { r -> if (r.isEmpty()) return@forEach }
        it
    }
    l.map {
        m.forEach { r -> if (r.isEmpty()) return@map 3 }
        it
    }
    l.map {
        run { if (it > 2) return@run }
        it
    }
    l.map {
        run { if (it > 2) return@map it }
        it
    }
}
