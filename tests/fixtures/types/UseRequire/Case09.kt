package c9

fun throwingFunction(): () -> Any = { throw IllegalArgumentException("message") }
