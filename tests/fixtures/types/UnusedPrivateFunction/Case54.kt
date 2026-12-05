package c54

class StringWrapper(
    val s: String
)

private operator fun List<StringWrapper>.get(s: String) =
    this.firstOrNull { it.s == s }
