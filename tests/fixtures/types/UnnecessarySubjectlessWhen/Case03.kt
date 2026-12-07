package c3
fun f(x: Any?) = when { null === x -> 0; (x) is String -> 1; else -> 2 }
