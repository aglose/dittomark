package c37

class C {
    val isInside = "bar" !in listOf("foo".toRegex())

    private operator fun Iterable<Regex>.contains(a: String): Boolean {
        return any { it.matches(a) }
    }
}
