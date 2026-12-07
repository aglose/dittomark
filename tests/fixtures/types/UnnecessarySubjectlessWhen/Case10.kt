package c10
fun f(x: Any) = when { x is String && x.isNotEmpty() -> 1; x is Int -> 2; else -> 3 }
