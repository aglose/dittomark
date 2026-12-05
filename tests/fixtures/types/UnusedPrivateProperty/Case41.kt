package c41

open class Super(private vararg val ignored: Any)
class Foo(private vararg val used: Any) : Super(used)
