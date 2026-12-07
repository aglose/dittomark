package c11
fun f(x: Any) { val d by lazy { x }; when { d is String -> 1; d is Int -> 2 } }
