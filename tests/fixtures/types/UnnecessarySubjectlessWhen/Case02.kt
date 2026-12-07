package c2
fun f(x: Any?) = when { x == null -> 0; x is String || x is Int -> 1; else -> 2 }
