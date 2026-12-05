package c38

// Typealiases to an array type.
typealias IntBoxes = Array<Int>
typealias Boxes<T> = Array<T>
typealias Strings = Array<String>

fun aliased(a: IntBoxes, b: Boxes<Int>, c: Boxes<String>, d: Strings, e: IntBoxes?) {}

fun aliasedResult(): IntBoxes = emptyArray()
