package c12
@Suppress("UnnecessarySubjectlessWhen") fun f(x: Any) = when { x is String -> 1; x is Int -> 2; else -> 3 }
