package c18

fun f(l: List<Int>, m: List<String>) {
    l.map { a -> m.map { a } }
    l.map { a -> m.map { it } }
    l.map { a -> m.map { b -> a } }
    l.map { m.map { it } }
    l.map { x -> val x = 3; x }
    l.map { val it = 3; it }
}
