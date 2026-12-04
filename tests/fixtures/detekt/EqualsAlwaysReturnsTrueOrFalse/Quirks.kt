package cases

// a top-level function that overrides nothing still has the modifier
override fun equals(other: Any?): Boolean = true

class KotlinAny {
    override fun equals(other: kotlin.Any?): Boolean {
        return false
    }
}

class SpacedType {
    override fun equals(other: Any ?): Boolean {
        return false
    }
}

class AnnotatedType {
    override fun equals(other: @Suppress("x") Any?): Boolean {
        return false
    }
}

class AnnotatedParam {
    override fun equals(@Suppress("x") other: Any?): Boolean {
        return false
    }
}

class Backticked {
    override fun `equals`(other: Any?): Boolean {
        return false
    }
}

class Parenthesized {
    override fun equals(other: Any?): Boolean {
        return (true)
    }
}

class ParenthesizedBody {
    override fun equals(other: Any?) = (true)
}

class NotBoolean {
    override fun equals(other: Any?): Boolean {
        return 1
    }
}

class NullBody {
    override fun equals(other: Any?) = null
}

class LabeledReturn {
    override fun equals(other: Any?): Boolean {
        return@equals true
    }
}

class LabeledStatement {
    override fun equals(other: Any?): Boolean {
        foo@ return true
    }
}

class NestedSameText {
    override fun equals(other: Any?): Boolean {
        listOf(1).forEach { if (it == 2) return true }
        return true
    }
}

class NestedDifferentText {
    override fun equals(other: Any?): Boolean {
        listOf(1).forEach { if (it == 2) return false }
        return true
    }
}

class NestedFirstThenDirect {
    override fun equals(other: Any?): Boolean {
        if (other == null) return true
        if (other is String) return true
        return true
    }
}

class NestedEmptyReturn {
    override fun equals(other: Any?): Boolean {
        listOf(1).forEach { if (it == 2) return@forEach }
        return true
    }
}

class DirectReturnsDiffer {
    override fun equals(other: Any?): Boolean {
        return true
        return false
        return other == this
    }
}

class FirstDirectNotConstant {
    override fun equals(other: Any?): Boolean {
        return other == this
        return true
    }
}

class NoReturn {
    override fun equals(other: Any?): Boolean {
        TODO()
    }
}

class EmptyBody {
    override fun equals(other: Any?): Boolean {
    }
}

class ExpressionReturn {
    override fun equals(other: Any?): Boolean = return true
}

class ExpressionIf {
    override fun equals(other: Any?): Boolean = if (other == null) true else true
}

class ExpressionRun {
    override fun equals(other: Any?): Boolean = run { return true }
}

class TwoAnnotations {
    override fun equals(other: Any?): Boolean {
        @Suppress("a") @Suppress("b")
        return false
    }
}

class AnnotatedNestedInIf {
    override fun equals(other: Any?): Boolean {
        if (other == null) {
            @Suppress("a")
            return false
        }
        return false
    }
}

class InnerFunction {
    fun outer() {
        // not visited: the rule does not descend into a function
        val o = object {
            override fun equals(other: Any?): Boolean {
                return true
            }
        }
        fun local() {
            class L {
                override fun equals(other: Any?) = true
            }
        }
    }

    val p = object {
        override fun equals(other: Any?): Boolean {
            return true
        }
    }

    val q = listOf(1).map {
        object {
            override fun equals(other: Any?) = false
        }
    }

    val viaAnonymous = fun() {
        val o = object {
            override fun equals(other: Any?) = false
        }
    }

    init {
        val o = object {
            override fun equals(other: Any?) = false
        }
    }

    val getter: Any
        get() {
            return object {
                override fun equals(other: Any?) = false
            }
        }
}

class DefaultValueParam {
    override fun equals(other: Any? = null): Boolean {
        return true
    }
}

class VarargParam {
    override fun equals(vararg other: Any?): Boolean {
        return true
    }
}

class Generic {
    override fun <T> equals(other: Any?): Boolean {
        return true
    }
}

class CommentInType {
    override fun equals(other: /* c */ Any?): Boolean {
        return true
    }
}

class CommentAfterType {
    override fun equals(other: Any? /* c */): Boolean {
        return true
    }
}

object Obj {
    override fun equals(other: Any?): Boolean {
        return true
    }
}

interface Iface {
    override fun equals(other: Any?): Boolean
}

enum class E {
    A {
        override fun equals(other: Any?): Boolean {
            return true
        }
    }
}

class LocalFunReturn {
    override fun equals(other: Any?): Boolean {
        fun inner(): Boolean {
            return false
        }
        return true
    }
}

class LocalFunReturnSame {
    override fun equals(other: Any?): Boolean {
        fun inner(): Boolean {
            return true
        }
        return true
    }
}

class ReturnInReturn {
    override fun equals(other: Any?): Boolean {
        return return true
    }
}

class TrueWithComment {
    override fun equals(other: Any?): Boolean {
        return /* yes */ true
    }
}

class NestedTextWithComment {
    override fun equals(other: Any?): Boolean {
        if (other == null) return  true // c
        return true
    }
}
