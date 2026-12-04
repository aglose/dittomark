package cases

// Issue 68: a bare `get` on the next line is the property's getter.
val a = 1
    get

val b = 2

// Issue 0: a nullable receiver is part of the extension's key.
fun String?.ext() {}
fun String.ext() {}
fun String?.ext(x: Int) {}
