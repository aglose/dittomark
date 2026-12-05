package c37

// A class of the project named Array is not kotlin.Array.
class Array<T>(val t: T)

fun function(array: Array<Int>) {}

fun returning(): Array<Int> = Array(1)
