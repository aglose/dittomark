package p

// The main run does not see this file, so `String.format` in A.kt is still the library's.
fun String.Companion.format(pattern: String, vararg args: Any?): String = pattern

fun same(): String = String.format("%d", 2)

fun lib(): String = "%d".format(3) + java.lang.String.format("%d", 4)
