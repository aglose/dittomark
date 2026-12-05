package c5

class Foo<T> {}

abstract class A {
    @Suppress("ForbiddenVoid")
    abstract fun method(param: Foo<Void>) : Foo<Void>
}

class B : A() {
    override fun method(param: Foo<Void>) : Foo<Void> {
        throw IllegalStateException()
    }
}
