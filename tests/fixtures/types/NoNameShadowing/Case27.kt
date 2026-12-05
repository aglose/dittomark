package c27

class Foo(val a: Int) {
    object A {
        fun foo() {
            listOf(1).map { a -> }
        }
        fun bar(a: Int) {}
        init {
            listOf(1).map { a -> }
            fun foo() {
                listOf(1).map { a -> }
            }
        }
    }
}
