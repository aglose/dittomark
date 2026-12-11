package com.example.shared

object Names {
    const val MIN_LENGTH = 3
    val ALLOWED = setOf("it", "x", "y")
}

fun isTooShort(name: String): Boolean = name.length < Names.MIN_LENGTH

class SuffixMatcher(private val suffixes: List<String>) {
    val size: Int
        get() = suffixes.size

    fun find(name: String): String? {
        for (suffix in suffixes) {
            if (name.length > suffix.length && name.endsWith(suffix)) return suffix
        }
        return null
    }
}
