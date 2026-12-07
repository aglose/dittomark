package c7
fun f(x: Any) = when { x is () -> Unit -> 1; x is String -> 2; else -> 3 }
