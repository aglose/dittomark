package cases

class Test {
    /**
     * asdf
     */
    private fun f() {}
}

/**
 * asdf
 */
fun f() {}

class Test2 {
    /**
     * asdf
     */
    fun f() {}
}

// --- beyond the Spec -------------------------------------------------------------------------

/** Top-level. */
private fun topLevel() {}

/** Internal. */
internal fun internalFun() {}

open class Kinds {
    /** Protected. */
    protected fun protectedFun() {}

    // a plain comment is not documentation
    private fun plainComment() {}

    /* neither is a block comment */
    private fun blockComment() {}

    @Suppress("x")
    /** After the annotation. */
    private fun afterAnnotation() {}

    @Suppress("x") /** Between annotation and modifier. */ private fun insideModifiers() {}

    private /** After the modifier. */ fun afterModifier() {}

    private fun /** After the keyword. */ afterKeyword() {}

    private fun beforeBody() /** Before the body. */ {}

    private fun insideBody() {
        /** Inside the body: not the function's. */
    }

    /** With a blank line. */

    private fun blankLine() {}

    /** Backticks. */
    private fun `backticked name`() {}

    /** Generic. */
    private fun <T> generic(t: T) = t

    /** Extension. */
    private fun String.extension() {}

    /** Suspend. */
    private suspend inline fun modifiers() {}

    /** Private override is still private. */
    private override fun toString() = ""

    /** Outer. */
    fun outer() {
        /** A local function cannot be private, but is not visited anyway. */
        fun local() {}
        val o = object {
            /** Inside a function: never visited. */
            private fun inLocalObject() {}
        }
        class Local {
            /** Inside a function: never visited. */
            private fun inLocalClass() {}
        }
        run {
            val p = object {
                /** Inside a function, in a lambda: never visited. */
                private fun inLambda() {}
            }
        }
    }

    val literal = object {
        /** In a property's object expression: visited. */
        private fun inObjectLiteral() {}
    }

    val lambda = {
        object {
            /** In a property's lambda: visited. */
            private fun inPropertyLambda() {}
        }
    }

    val accessor: Any
        get() = object {
            /** In a getter: visited. */
            private fun inGetter() {}
        }

    init {
        object {
            /** In an initializer block: visited. */
            private fun inInit() {}
        }
    }

    constructor() {
        object {
            /** In a constructor body: visited. */
            private fun inConstructor() {}
        }
    }

    val anonymous = fun() {
        object {
            /** In an anonymous function, which is a function: never visited. */
            private fun inAnonymous() {}
        }
    }

    companion object {
        /** In a companion. */
        private fun inCompanion() {}
    }

    private class Nested {
        /** In a private class, but not private itself. */
        fun notPrivate() {}

        /** Private in a private class. */
        private fun reallyPrivate() {}
    }

    enum class E {
        A {
            /** In an enum entry. */
            private fun inEntry() {}
        };

        /** In an enum. */
        private fun inEnum() {}
    }
}

interface I {
    /** Private in an interface. */
    private fun inInterface() {}
}
