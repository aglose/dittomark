package adversarial

// excludeClassPattern looks at the class, interface or enum entry a property is a direct member
// of, by its name without backticks.
class Foo<T> {
    val Excluded_Member = 1
    private val Excluded_Private = 1

    fun f() {
        val Bad_Local = 1
    }

    init {
        val Bad_Init = 1
    }

    class Nested {
        val Bad_Nested = 1
    }

    inner class Bar {
        val Excluded_Inner = 1
    }

    val literal = object {
        val Skipped_Literal = 1
    }

    companion object {
        val Skipped_Companion = 1
    }
}

enum class Color {
    Foo {
        val Excluded_Entry = 1
    },
    Baz {
        val Bad_Entry = 1
    };

    val Bad_Enum = 1
}

enum class Bar {
    A {
        val Bad_In_A = 1
    };

    val Excluded_Enum = 1
}

interface Foo {
    val Excluded_Interface: Int
}

class `Foo` {
    val Excluded_Ticked = 1
}

class `Foo ` {
    val Bad_Ticked_Space = 1
}

class FooBar {
    val Bad_Partial = 1
}

class foo {
    val Bad_Case = 1
}

fun Foo() {
    val Bad_In_Function_Named_Foo = 1
}

object Foo {
    val Skipped_Object = 1
}

class Outer {
    class Foo {
        val Excluded_Nested_Foo = 1

        fun g() {
            class Local {
                val Bad_Local_Class = 1
            }

            class Bar {
                val Excluded_Local_Bar = 1
            }
        }
    }

    val Bad_Outer = 1
}

annotation class Bar {
    companion object {
        val Skipped = 1
    }
}

fun interface Foo {
    fun run()
    val Excluded_Fun_Interface: Int get() = 1
}

class {
    val Bad_Nameless_Class = 1
}
