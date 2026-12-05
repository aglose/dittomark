package own.scopes

interface WithCompanion {
    companion object {
        private fun inInterfaceCompanion() = 1
    }
    object Nested {
        private fun inInterfaceObject() = 1
    }
    class NestedClass {
        private fun inInterfaceClass() = 1
    }
}

enum class E {
    A {
        private fun inEntry() = 1
    };
    private fun inEnum() = 1
}

object Obj {
    private fun inObject() = 1
}

fun outer() {
    val o = object {
        private fun inLiteral() = 1
    }
    fun local() = 1
}

class Companion {
    companion object {
        private fun fromClass() = 1
        private fun fromClass(a: Int) = a
    }
    fun use() = fromClass()
}
