private abstract class Foo {
    abstract fun bar()
}

private object Bar {
    private fun foo() = object : Foo() {
        override fun bar() = Unit
    }
}
