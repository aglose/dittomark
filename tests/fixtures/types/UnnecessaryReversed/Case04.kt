package c4
fun f(l: List<String>) = l.sortedByDescending { it.length }.asReversed()
