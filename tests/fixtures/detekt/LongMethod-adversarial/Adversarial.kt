package fixtures.longmethod.adversarial

// Every function is reported (allowedLines is negative), so each count is checked.

interface NoBodies {
    fun abstractOne()
    fun withDefault() = 1
}

abstract class Abstract {
    abstract fun none(a: Int): Int
    external fun ext()
}

fun interface Sam {
    fun call()
}

fun oneLine() {}

fun oneLineExpr() = 1

fun emptyBlock() {
}

fun blockCommentKinds() {
    /**/
    println()
    /***/
    println()
    /****/
    println()
    /** */
    /* /** nested */ */
    /* plain */
    /**
     */
    /** a */ /** b */
    /*
     * /** inside plain
     */
     */
}

fun docInExpression(a: Int) = foo(
    /** doc
     * more
     */
    a,
    /* plain
       comment */
    a
)

fun docBeforeExpressionBody(a: Int) =
    /**
     * outside the body
     */
    a + 1

fun docInTemplate(a: Int): String {
    return "x ${
        /**
         * in a template
         */
        a
    } y"
}

fun rawStrings(a: Int) {
    val s = """


    """
    val t = """a
b""" + """c
${
        a
    }

$a
"""
    val u = """
        ${"""
            inner

        """}
    """.trimIndent()
}

fun multiDollar(a: Int) {
    val s = $$"""
        $a
        $$a

        $${
            a
        }
    """
}

fun rawStringQuotes() {
    val s = """"
"quoted"
""""
    val t = """ "" "
 "" """"
}

fun rawEndsWithNewlines() = """
first



"""

fun semicolonsAndLabels(list: List<Int>) {
    ;
    outer@
    for (i in list) {
        inner@

        for (j in list) {
            if (j > i)
                break@outer
            else
                continue@inner
        }
    }
    ;;
}

fun elseAndParens(a: Int) {
    if (a > 0) {
    }
    else
    {
    }
    foo(
        a
    )
        .let {
            it
        }
        ?.let
        {
            it
        }
}

fun foo(a: Int): Int? = a

class Holder {
    /** doc on member */
    @Suppress("unused")
    private
    inline
    fun <
        T
    > modifiersOnLines(
        a: T
    ): Int
        where T : Any
    {
        return 1
    }

    val prop: Int
        get() {
            fun inAccessor() {
                println()
                println()
            }
            return 1
        }

    val lazyProp by lazy {
        fun inLambda() {
            println()
            fun inLambdaNested() {
                println()
            }
        }
        1
    }

    init {
        fun inInit() {
            /** doc */
            fun inInitNested() {
                println()
            }
        }
    }

    constructor(a: Int) {
        fun inConstructor() {
            println()
        }
    }

    companion object {
        fun `in companion`() {
            println()
        }
    }
}

enum class E {
    A {
        override fun f() {
            println()
            println()
        }
    },
    B {
        override fun f() = Unit
    };

    abstract fun f()
}

// A doc comment before a nested function is part of it; an earlier one is not.
fun docBinding() {
    println()
    /** dangling one */

    // plain

    /**
     * bound, with a blank line after
     */

    // plain again
    fun nested() {
        println()
    }
    /**
     * trailing, dangling
     */
}

fun docAtBlockStart() { /** first
     */ fun nested() {
        println()
    }
}

fun docTrailingNested() {
    fun nested() {
        println()
    } /** trailing
    doc */
    println()
}

fun docBetweenModifiers() {
    @Suppress("unused")
    /**
     * between annotation and fun
     */
    fun nested() {
    }
}

fun nestedSharingLines() {
    println(); fun a() {}; fun b() {
        println()
    }; println()
    val f = fun() {
        println()
    }; val g = fun() {}
}

fun nestedWithAnnotationsAndModifiers() {
    println()
    @Suppress(
        "unused"
    )
    inline
    fun <T> nested(
        a: T
    ): T {
        return a
    }
}

fun fourLevels() {
    fun l1() {
        fun l2() {
            fun l3() {
                println()
            }
            println()
        }; fun l2b() {}
        println()
    }
}

fun nestedOnOneLine() { fun a() { fun b() {}; fun c() {} } }

fun nestedInCall(list: List<Int>) {
    list.forEach {
        fun inLambda() {
            println()
        }
        inLambda()
    }
    foo(run {
        /** doc */
        fun inArgument() {
        }
        1
    })
}

fun nestedInObjectLiteral() = object : Runnable {
    /** doc */
    override fun run() {
        println()
        class Local {
            fun deep() {
                println()
            }
        }
    }

    fun other() = 1
}

fun expressionBodyIsFunction() = fun() {
    println()
    println()
}

fun expressionBodyIsDocumentedFunction() =
    /**
     * doc
     */
    fun() {
        println()
    }

fun anonymousForms(list: List<Int>) {
    list.map(fun(i: Int): Int {
        return i
    })
    val labeled = l@ fun() {
        return@l
    }
    val annotated = @Suppress("unused") fun() {
    }
    val documented =
        /** doc */
        fun() {
        }
    val commented =
        // comment
        fun() {
        }
    (fun() {
        println()
    })()
}

fun nestedInDefaultOfNested() {
    fun nested(
        f: () -> Unit = fun() {
            println()
        }
    ) {
        f()
    }
}

fun defaultArgumentWithDoc(
    f: () -> Unit =
        /**
         * doc
         */
        fun() {
        },
    g: () -> Unit = {
        fun inLambdaDefault() {
        }
    }
) {
    println()
}

val topLevelLambda = {
    fun inTopLevelLambda() {
        println()
        fun deeper() {
            println()
        }
    }
}

val topLevelAnonymous = fun() {
    fun inAnonymous() {
        println()
    }
    println()
}

val topLevelLabeled = l@ fun() {
    println()
}

val topLevelAnnotated = @Suppress("unused") fun() {
    println()
}

val topLevelParenthesized = (
    // comment
    fun() {
        println()
    }
)

val topLevelCall = foo2(
    /** doc */
    fun() {
        println()
    },
    /* plain */ fun() {
    }
)

fun foo2(a: () -> Unit, b: () -> Unit) = Unit

fun String.extension() {
    println()
}

operator fun Int.invoke(
    a: Int
) = a +
    this

fun whenBody(a: Int) = when (a) {
    1 -> "one"

    2 ->
        "two"
    // comment
    else -> {
        "many"
    }
}

fun tryBody() = try {
    1
} catch (e: Exception) {
    2
} finally {
}

fun stringConcatenation() = "a" +
    "b" +

    "c"

fun charsAndNumbers() {
    val c = '\n'
    val d = '"'
    val e = "'"
    val q = "\""
    val r = "\\"
    val t = "${"}"}"
    val n = 1_000
}

fun trailingLambdas() {
    run {
    }
    run
    {
    }
}
