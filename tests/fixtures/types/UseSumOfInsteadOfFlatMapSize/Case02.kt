package c2
fun f(l: List<List<Int>>) = l.flatMap { it }.count()
