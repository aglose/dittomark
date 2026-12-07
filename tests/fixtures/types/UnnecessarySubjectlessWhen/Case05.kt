package c5
fun f(x: Any) { var y = x; when { y is String -> 1; y is Int -> 2 } }
