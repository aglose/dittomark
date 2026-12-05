package c23

fun test(foo: Foo) {
    foo.apply {
        bar {
            baz = 2
        }
    }
}

class Foo {
    fun bar(f: () -> Unit) {
    }
    var baz = 1
}
