package c1
fun f(x: Any) = when { x is String -> 1; x is Int -> 2; else -> 3 }
