package cases

class WhateverTest {
    fun SHOULD_NOT_BE_FLAGGED() {}
    class Nested {
        fun NESTED_IS_FLAGGED() {}
    }
    fun member() {
        fun LOCAL_IS_FLAGGED() {}
    }
    companion object {
        fun IN_COMPANION_IS_NOT() {}
    }
    val p = object {
        fun IN_LITERAL_IS_FLAGGED() {}
    }
}

class Bar {
    fun MYFun() {}
}

object Foo {
    fun MYFun() {}
}

class FooBar {
    fun MYFun() {}
}

class `Bar`<T> : Any() {
    fun MYFun2() {}
}

enum class E {
    Foo { fun IN_ENTRY() {} },
    Other { fun IN_OTHER_ENTRY() {} };
    fun IN_ENUM() {}
}

interface SomeTest {
    fun IN_INTERFACE()
}

class Outer {
    companion object {
        fun IN_UNNAMED_COMPANION() {}
    }
    object Bar {
        fun IN_NESTED_OBJECT() {}
    }
}
class Outer2 {
    companion object Foo {
        fun IN_NAMED_COMPANION() {}
    }
}

fun TOP_LEVEL() {}
fun Foo.EXTENSION_OF_EXCLUDED() {}

fun local() {
    class Bar {
        fun IN_LOCAL_CLASS() {}
    }
}
