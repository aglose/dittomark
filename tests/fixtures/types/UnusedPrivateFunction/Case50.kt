package c50

class StringWrapper(
    val s: String
)

class TestWrapper {
    private operator fun List<StringWrapper>.get(s: String) =
        this.firstOrNull { it.s == s }
}
