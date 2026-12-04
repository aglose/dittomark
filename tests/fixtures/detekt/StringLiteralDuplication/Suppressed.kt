@file:Suppress("unused")

@Suppress("StringLiteralDuplication")
class Duplication {
    var s1 = "lorem"
    fun f(s: String = "lorem") {
        s1 == "lorem"
    }
}

// The finding is at the first occurrence: suppressing there is enough.
@Suppress("StringLiteralDuplication")
val first = "ipsum"
val second = "ipsum"
val third = "ipsum"

// Suppressing elsewhere is not.
val one = "dolor"
@Suppress("StringLiteralDuplication")
val two = "dolor"
@Suppress("StringLiteralDuplication")
val three = "dolor"

// The file annotation's own strings are in an annotation.
val unused1 = "unused"
val unused2 = "unused"
