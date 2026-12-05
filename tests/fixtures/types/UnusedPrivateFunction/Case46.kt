package c46

class Test {
    private fun foo() {}
    private fun foo(x: Int) {}

    fun bar() {
        val ref1: () -> Unit = ::foo
        val ref2: (Int) -> Unit = ::foo
    }
}
