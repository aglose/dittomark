package c1
fun f(l: List<List<Int>>) = l.flatMap { it }.size
