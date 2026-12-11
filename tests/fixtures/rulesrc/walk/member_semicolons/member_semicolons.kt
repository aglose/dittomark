// Declarations that take the `;` after them, then another declaration on the same line.
class C { val a = 1; fun f() {} }
class D {
    fun e() = 1; fun g() {}
    typealias U = Int; val b = 2
    val c: Int get() = 1; val d = 4
    var h = 0
        private set; val i = 5
}
