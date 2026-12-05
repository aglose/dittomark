package c56

class StringWrapper(
    val s: String
)

class Test(
    private val strings: List<StringWrapper>
) {
    fun getWrapperForString(s: String) = strings.get(s)
}

private operator fun List<StringWrapper>.get(s: String) =
    this.firstOrNull { it.s == s }
