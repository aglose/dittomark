package c6
fun f(x: Any) = when { x is MutableList<*> -> 1; x is String -> 2; else -> 3 }
