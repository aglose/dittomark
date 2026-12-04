package c9

class A<T> {
    private var a = 1

    fun foo(): A<T> = apply {
        a = 2
    }
}
