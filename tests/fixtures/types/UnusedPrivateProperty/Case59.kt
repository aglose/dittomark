package c59

open class Parent(val ignored: Any)
class Test(used: Any) : Parent(used)
