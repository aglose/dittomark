package t13.test

import t13.test.Outer.Inner

open class Something<T>

class Foo : Something<Inner>()
