class Bar
private interface Foo<in T> {
    operator fun invoke(b: T): Unit
}

data class FooOne(val b: Bar) : Foo<Bar> {
    override fun invoke(b: Bar): Unit = Unit
}
