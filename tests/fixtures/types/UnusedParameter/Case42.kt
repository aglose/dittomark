package c42

class Other { val unused = 1 }
class A {
    fun foo(unused: Int) {
        println(Other().unused)
    }
}
