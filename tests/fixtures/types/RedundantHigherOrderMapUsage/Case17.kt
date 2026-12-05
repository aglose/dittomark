package c17

fun f(l: List<Int>) {
    l.map { it -> it }
    l.map { x: Int -> x }
    l.map { _ -> 1 }
    l.map { x -> x as Int }
    l.map { x -> (x) }
    l.map { x -> x!! }
    l.map { it.also { } }
    l.map { x -> val y = x; y }
    l.map { x -> println(); x }
}
