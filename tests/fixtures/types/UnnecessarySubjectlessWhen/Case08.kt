package c8
fun f(x: Any) = when { x is String -> 1; x is String -> 2; else -> 3 }
