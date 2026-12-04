private val elements = listOf(42).filterIsInstance<Something<Int>>()
private abstract class Something<E>: Collection<E>
