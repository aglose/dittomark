package cases

/**
 * asdf
 */
private val v = 1

/**
 * asdf
 */
val w = 1

class Test {
    /**
     * asdf
     */
    private val v = 1
}

class Test2 {
    /**
     * asdf
     */
    val v = 1
}

// --- beyond the Spec -------------------------------------------------------------------------

/** Internal. */
internal val internalVal = 1

open class Kinds(
    /** A constructor property is a parameter, not a property. */
    private val ctor: Int,
) {
    /** Protected. */
    protected val protectedVal = 1

    // a plain comment is not documentation
    private val plainComment = 1

    /* neither is a block comment */
    private val blockComment = 1

    @Suppress("x")
    /** After the annotation. */
    private val afterAnnotation = 1

    @Suppress("x") /** Between annotation and modifier. */ private val insideModifiers = 1

    private /** After the modifier. */ val afterModifier = 1

    private val /** After the keyword. */ afterKeyword = 1

    private val beforeInitializer = /** Before the initializer. */ 1

    private val withGetter: Int
        /** The getter's doc comment. */
        get() = 1

    /** With a blank line. */

    private val blankLine = 1

    /** Backticks. */
    private val `backticked name` = 1

    /** Var. */
    private var mutable = 1

    /** Lateinit. */
    private lateinit var late: String

    /** Delegated. */
    private val delegated by lazy { 1 }

    /** Extension. */
    private val String.extension: Int get() = 1

    /** Outer. */
    val outer = object {
        /** Inside a property: never visited. */
        private val inObjectLiteral = 1
    }

    /** Outer. */
    val outerLambda = {
        object {
            /** Inside a property's lambda: never visited. */
            private val inLambda = 1
        }
    }

    val outerGetter: Any
        get() = object {
            /** Inside a property's getter: never visited. */
            private val inGetter = 1
        }

    val outerDelegate by lazy {
        object {
            /** Inside a property's delegate: never visited. */
            private val inDelegate = 1
        }
    }

    fun function() {
        /** A local variable cannot be private. */
        val local = 1
        object {
            /** In a function's object expression: visited. */
            private val inLocalObject = 1
        }
        class Local {
            /** In a local class: visited. */
            private val inLocalClass = 1
        }
        val holder = object {
            /** In a local variable, which is a property: never visited. */
            private val inLocalProperty = 1
        }
    }

    init {
        object {
            /** In an initializer block: visited. */
            private val inInit = 1
        }
    }

    companion object {
        /** In a companion. */
        private const val CONSTANT = 1
    }

    private class Nested {
        /** In a private class, but not private itself. */
        val notPrivate = 1

        /** Private in a private class. */
        private val reallyPrivate = 1
    }

    enum class E {
        A {
            /** In an enum entry. */
            private val inEntry = 1
        };

        /** In an enum. */
        private val inEnum = 1
    }
}

/** A destructuring declaration is not a property. */
private val (a, b) = 1 to 2
