package c52

class StringWrapper(
    val s: String
)

class TestWrapper(
    private val strings: List<StringWrapper>
) {
    fun getWrapperForString(a: String, b: String) = strings[a, b]

    private operator fun List<StringWrapper>.get(a: String, b: String) =
        this.firstOrNull { it.s == b }
}
