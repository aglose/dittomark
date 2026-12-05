package c23

fun f(l: List<Int>) {
    l.map {
        if (it > 1) return@map it
        return@map it
    }
    l.map {
        return@map it
    }
    l.map {
        println()
        return@map it
    }
    l.map { x -> return@map x }
    l.map { return@map 1 }
}
