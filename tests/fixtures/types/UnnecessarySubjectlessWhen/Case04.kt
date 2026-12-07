package c4
class C(val a: Any) {
    fun f() = when { this is String -> 1; this is Int -> 2; else -> 3 }
    fun g() = when { a is String -> 1; a is Int -> 2; else -> 3 }
}
