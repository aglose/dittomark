package c40

open class Parent(private vararg val unused: Any)
class Child(private vararg val used: Any) : Parent(used)
