package c31

fun f(l: List<Int>) {
    l.map { listOf(1).map { it } }
    l.map { x ->
        l.map { y ->
            x
        }
        x
    }
    l.map { x -> l.map { return@map x } }
    l.map { x -> l.forEach { return@map x }; x }
    l.map { x -> object { fun g() { return@map x } }; x }
}
