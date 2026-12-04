class Parent {
    private class Foo {
        constructor(a: Int)
    }

    private val list = listOf(1).map(::Foo)
}
