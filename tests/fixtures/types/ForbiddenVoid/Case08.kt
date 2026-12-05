package c8

interface A<T>

class B {
    fun method(): A<Void>? = null
}

class C(private val b: B) {
    fun method() {
        val a: A<Void>? = b.method()
    }
}

class D : A<Void>
