package own2

typealias Alias = Product

class Product<T>(val value: T?) {
    companion object {
        fun product(): Product<Int> = Product(1)
        fun PRODUCT(): Product<String>? = null
    }
}

class Plain {
    companion object {
        val plain = 1
        const val PLAIN = 2
        fun plain(x: Int): own2.Plain = Plain()
        fun Plain(): Plain? = null
        fun plainAlias(): Alias = Product(1)
    }
}

class Expr {
    companion object {
        fun expr() = Expr()
        fun EXPR() = Expr.create()
        fun create() = Expr()
        fun nullable(c: Boolean) = if (c) Expr() else null
        fun nothing() = TODO()
        fun nothingToo(): Nothing = TODO()
    }
}

class Other {
    companion object {
        fun other() = Other2()
        fun OTHER() = null
        fun other(x: Int) = x
        fun other(x: String) = x.length
        fun other(vararg x: Int) = x
        fun other(a: Boolean, b: Boolean) = listOf(Other())
        fun other(f: () -> Other) = f
        fun <T> other(t: T) = t
        fun other(b: Boolean) = run { Other() }
        fun other(c: Char) = c.toString()
        fun other(s: Short) = Other::class
        fun other(l: Long) = this
        fun other(d: Double) = this@Companion
    }
}

class Other2

class Generic<T> {
    companion object {
        fun generic() = Generic<Int>()
        fun GENERIC(): Generic<*> = Generic<String>()
        fun Generic(): List<Generic<Int>> = emptyList()
    }
}

class Named {
    companion object Factory {
        fun named() = Named()
        fun Factory() {}
        val Named = 1
    }
}

class Outer {
    class Nested {
        companion object {
            fun nested() {}
            fun nested2() = Nested()
        }
    }
    companion object {
        fun outer() = Nested()
    }
}

abstract class Abstract {
    companion object {
        abstract fun abstract()
    }
}

interface Face {
    companion object {
        fun face() = 1
    }
}

class Annotated {
    companion object {
        @JvmStatic
        fun annotated() = 1

        @JvmStatic fun ANNOTATED(): @Suppress("x") Annotated = Annotated()
    }
}

class WithBlock {
    companion object {
        fun withBlock() {
            println()
        }
        fun WITHBLOCK(): WithBlock {
            return WithBlock()
        }
    }
}

class Imported {
    companion object {
        fun imported() = java.lang.StringBuilder()
        fun IMPORTED() = Unresolved()
    }
}
