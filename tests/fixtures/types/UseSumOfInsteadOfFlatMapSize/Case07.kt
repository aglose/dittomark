package c7
fun f(l: List<List<Int>>) = l.flatMap { it }.first()
