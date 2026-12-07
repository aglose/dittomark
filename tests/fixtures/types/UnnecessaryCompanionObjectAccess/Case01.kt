package case01

class Foo {
    object RegularObj {
        fun objFun() {}
    }

    companion object {
        val x: Int = 1
        fun bar() {}
        class Nested
        object NestedObj
    }
}

class Bar {
    companion object Factory {
        fun create(): Bar = Bar()
    }
}

fun test() {
    Foo.Companion.bar()
    val a = Foo.Companion.x
    val b = Foo.Companion::bar
    val c = Foo.Companion::x
    val d = case01.Foo.Companion.bar()
    val e = Bar.Factory.create()
    val f = Bar.Factory::create
    val ok1 = Foo.Companion.Nested()
    val ok2 = Foo.Companion.NestedObj
    val ok3 = Foo.Companion::Nested
    val ok4 = Foo.Companion
    val ok5 = Foo.RegularObj.objFun()
    val ok6 = Foo.bar()
    println("$a $b $c $d $e $f $ok1 $ok2 $ok3 $ok4 $ok5 $ok6")
}
