package adversarial

// A function without a name is reported whatever the prefixes.
data class Anonymous(val x: Int) {
    fun() {}
    fun String.() {}
    fun named() {}
}
