package cases

class Bar {
    val MYVar = 3

    fun f() {
        val Local = 1
    }

    class Baz {
        val InNestedOfExcluded = 1
    }

    companion object {
        val MYVar = 3
    }
}

object Foo {
    val MYVar = 3
}

class FooBar {
    val MYVar = 3
}

class `Foo` {
    val MYVar = 3
}

enum class Entries {
    Foo {
        val InExcludedEntry = 1
    },
    Other {
        val InOtherEntry = 1
    };

    val InEnum = 1
}

interface Bar2 {
    val MYVar: Int
}

fun Bar() {
    val InFunctionNamedBar = 1
}
