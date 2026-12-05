package c14

val testSequence: Sequence<Int>? = listOf(1).asSequence()
val nonNullableTestSequence = testSequence.orEmpty()
