// No package: comments first.

// The nested function is measured by its body (6); the outer one loses the nested one whole,
// its doc comment's two lines included: 14 - 10 = 4.
fun outerWithDocumentedNested() {
    println()
    /**
     * Documented.
     */
    @Suppress("unused")
    fun documentedNested() {
        println()
        println()
        println()
        println()
    }
    println()
}

// The line shared with the nested function is subtracted: 7 lines, minus 1 = 6?
fun sharedLine() {
    println()
    println()
    println(); fun tiny() {}
    println()
    println()
}

// Three levels. inner2's body is 6, inner1's body is 9 (inner2 included), the outer one is
// 13 - 10 = 3.
fun threeLevels() {
    println()
    fun inner1() {
        println()
        fun inner2() {
            println()
            println()
            println()
            println()
        }
        println()
    }
}

// An anonymous function in a default argument is taken off the body though it is not in it:
// 6 - 2 = 4.
fun defaultArgument(
    f: () -> Unit = fun() {
    }
) {
    println()
    println()
    println()
    println()
}

// The same body without it: 6.
fun defaultArgumentNone(
    f: () -> Unit = {
    }
) {
    println()
    println()
    println()
    println()
}

// An anonymous function that is not nested: 6.
val anonymous = fun() {
    println()
    println()
    println()
    println()
}

val anonymousWithComment =
    // a comment above
    fun() {
        println()
        println()
        println()
        println()
    }

val anonymousWithDoc =
    /** a doc comment above */
    fun() {
        println()
        println()
        println()
        println()
    }

// A nested anonymous function: its body is 6; the outer one is 8 - 6 = 2.
fun outerOfAnonymous() {
    val f = fun() {
        println()
        println()
        println()
        println()
    }
}

// A method of a local class is nested: its body is 6; the outer one is 10 - 6 = 4.
fun outerOfLocalClass() {
    class Local {
        fun method() {
            println()
            println()
            println()
            println()
        }
    }
}

// A method of an object literal in a property is not nested: 6.
val literal = object : Runnable {
    override fun run() {
        println()
        println()
        println()
        println()
    }
}

class Members {
    fun method() {
        println()
        println()
        println()
        println()
    }

    companion object {
        fun inCompanion() {
            println()
            println()
            println()
            println()
        }
    }

    init {
        fun inInit() {
            println()
            println()
            println()
            println()
        }
    }
}

// Two nested functions with doc comments: 16 - 5 - 5 = 6.
fun twoNested() {
    println()
    println()
    println()
    println()
    /** One. */
    fun one() {
        println()
        println()
    }
    /**
     * Two.
     */
    fun two() {
    }
}

@Suppress("LongMethod")
fun suppressed() {
    println()
    println()
    println()
    println()
}
