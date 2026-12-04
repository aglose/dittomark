package fixtures.longmethod.adversarial2

// allowedLines is negative: every function is reported with its count.

fun nbspLine() {
    println(1)
 
    println(2)
}

fun formFeedLine() {
    println(1)

    println(2)
}

fun lineSeparatorInBody() {
    println(1) println(2)
    println(3)
}

fun lineSeparatorInString() {
    val s = """a b cd"""
    val t = "a b"
}

fun kdocInTemplate() {
    val s = "${/** doc */ 1}"
    val t = """
        ${
            /** doc */
            2
        }
    """
}

fun emptyKdoc() {
    /***/
    println(1)
    /**/
    println(2)
}

fun kdocOnOneLineEach() {
    /** a */ println(1)
    println(2) /** b */
    /**
     * c */ println(3)
}

fun nestedFunctionDocs() {
    /**
     * doc of local
     */
    fun local() {
        println(1)
    }
    // plain
    fun local2() = 1
    /** doc */ // and plain
    fun local3() = 2
    println(3)
}

fun nestedAnonymousWithDoc() {
    val f = /** doc */ fun() {
        println(1)
    }
    val g =
        /**
         * doc
         */
        fun() {}
    run(/** doc */ fun() {})
    listOf(1).map /** doc */ { it }
}

fun exprBodyAnonymous() = /** doc
*/ fun() {
    println(1)
}

fun exprBodyAnnotatedAnonymous() = @Suppress("x") fun() {
    println(1)
}

fun exprBodyLabeledAnonymous() = l@ fun() {
    println(1)
}

fun exprBodyParenAnonymous() = (fun() {
    println(1)
})

fun withLocalClassFunctions() {
    class Local {
        /** doc */
        fun a() {
            println(1)
        }
    }
    object : Any() {
        override fun toString(): String {
            return ""
        }
    }
    println(2)
}

fun defaultArgumentFunction(f: () -> Unit = fun() {
    println(1)
}) {
    println(2)
}

fun receiverAnonymous() {
    val f = fun Int.(): Int {
        return this
    }
}

fun backtickedAnonymousCall() {
    `fun`()
}

fun `fun`() {}

fun `name with spaces`() {
    println(1)
}
