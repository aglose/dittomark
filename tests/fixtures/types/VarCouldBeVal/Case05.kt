package c5

class MyClass(var a: Int)

private var a = 1
private val myObj = MyClass(1)

fun foo() {
    with(myObj) {
        a = 2
    }
}
