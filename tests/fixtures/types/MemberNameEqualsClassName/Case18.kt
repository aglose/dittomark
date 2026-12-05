package c18

open class A {
    companion object {
        fun a(condition: Boolean): A {
            return if (condition) B() else C()
        }
    }
}

class B: A()

class C: A()
