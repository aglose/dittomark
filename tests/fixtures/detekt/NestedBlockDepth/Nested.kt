// No package here.

// A local function is not looked at on its own: its levels add to the outer function's, which
// is the one reported.
fun outer() {
    if (true) {
        if (true) {
            fun local() {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    }
}

// On its own the local function would be too deep; it is never reported, and the outer one
// does not look into the call that holds it.
fun outerOfHidden() {
    listOf(1).map {
        fun hidden() {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                            if (true) {
                            }
                        }
                    }
                }
            }
        }
    }
}

// The same for a method of a local class and of an object literal.
fun outerOfLocalClass() {
    if (true) {
        class Local {
            fun method() {
                if (true) {
                    if (true) {
                        if (true) {
                            if (true) {
                            }
                        }
                    }
                }
            }
        }
    }
}

fun outerOfLiteral(): Any {
    return object : Runnable {
        override fun run() {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                            if (true) {
                            }
                        }
                    }
                }
            }
        }
    }
}

// An object literal in a property is not inside a function: its method is looked at.
val literal = object : Runnable {
    override fun run() {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    }
}

// A function in a lambda in a property likewise.
val lambda = run {
    fun inLambda() {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    }
}

// An anonymous function has no name.
val anonymous = fun() {
    if (true) {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                    }
                }
            }
        }
    }
}

val anonymousWithComment =
    // a comment
    fun() {
        for (a in 1..2) for (b in 1..2) for (c in 1..2) for (d in 1..2) for (e in 1..2) println()
    }

class Members {
    fun `back ticks`() {
        try {
            try {
                try {
                    try {
                        try {
                        } finally {
                        }
                    } finally {
                    }
                } finally {
                }
            } finally {
            }
        } finally {
        }
    }

    companion object {
        @Suppress("NestedBlockDepth")
        fun suppressed() {
            while (true) while (true) while (true) while (true) while (true) println()
        }

        fun inCompanion() {
            while (true) while (true) while (true) while (true) while (true) println()
        }
    }

    init {
        fun inInit() {
            do do do do do println() while (true) while (true) while (true) while (true) while (true)
        }
    }

    val property: Int
        get() {
            // Not a function: a getter is not looked at.
            if (true) { if (true) { if (true) { if (true) { if (true) { } } } } }
            return 1
        }
}

// Calls one after the other do not add up.
fun chain(a: Int?) {
    a.let { it }.let { it }.let { it }.let { it }.let { it }.let { it }
    a?.let { a?.let { a?.let { a?.let { 1 } } } }
}

fun chainDeep(a: Int?) {
    a?.let { a?.let { a?.let { a?.let { a?.let { 1 } } } } }
}
