package fixtures.methodoverloading.adversarial.crlf

// This file has CRLF line endings; the receiver's text has a line break in it.
fun Map<String,
    Int>.twoLines() {}
fun Map<String,
    Int>.twoLines(i: Int) {}

class Crlf {
    fun f() {}
    fun f(i: Int) {}
}
