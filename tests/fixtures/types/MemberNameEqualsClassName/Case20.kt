package c20

open class A {
  companion object {
    fun a(condition: Boolean) = if (condition) B() else C()
  }
}

class B: A()

class C: A()
