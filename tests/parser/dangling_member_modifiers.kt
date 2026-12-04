// Modifiers or annotations left at the end of a class body: a modifier list, then an error.

class A1 { private }
class A2 { @Ann(/* c */) }
class A3 { private /* c */ }
class A4 { @Ann /* c */ }
class A5 { @Ann(1) }
annotation class Ann(val x: Int = 0)
