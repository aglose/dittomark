package cases

fun names() {
    try {
    } catch (_: Exception) {
    }
    try {
    } catch (ignore: Exception) {
    }
    try {
    } catch (ignored: Exception) {
    }
    try {
    } catch (expected: Exception) {
    }
    try {
    } catch (expectedFailure: Exception) {
    }
    try {
    } catch (Ignored: Exception) {
    }
    try {
    } catch (unexpected: Exception) {
    }
    try {
    } catch (`ignore`: Exception) {
    }
    try {
    } catch (`e`: Exception) {
        println(e)
    }
    try {
    } catch (e: Exception) {
        println(`e`)
    }
    try {
    } catch (`e`: Exception) {
        println(`e`)
    }
}

fun types() {
    try {
    } catch (e: java.lang.InterruptedException) {
    }
    try {
    } catch (e: interruptedexception) {
    }
    try {
    } catch (e: MyNumberFormatExceptionSubclass) {
    }
    try {
    } catch (e: PARSEEXCEPTION?) {
    }
    try {
    } catch (e: java.text.ParseException) {
    }
    try {
    } catch (e: Wrapper<NumberFormatException>) {
    }
    try {
    } catch (e: NumberFormat) {
    }
    try {
    } catch (e: Number.FormatException) {
    }
    try {
    } catch (e: @Anno(InterruptedException::class) Exception) {
    }
    try {
    } catch (@Anno(InterruptedException::class) e: Exception) {
    }
    try {
    } catch (e: Exception) {
        // A type named in the body counts as a use.
        val x = 1 as NumberFormatException
    }
    try {
    } catch (e: Exception) {
        val x: List<ParseException>? = null
    }
    try {
    } catch (e: Exception) {
        if (cause is InterruptedException) return
    }
    try {
    } catch (e: Exception) {
        println(InterruptedException::class)
    }
    try {
    } catch (e: Exception) {
        println(java.net.MalformedURLException::class)
    }
    try {
    } catch (e: Exception) {
        println("NumberFormatException")
    }
    try {
    } catch (e: Exception) {
        println(numberFormatException)
    }
    try {
    } catch (e: Exception) {
        foo(ParseException = 1)
    }
    try {
    } catch (e: Exception) {
        println("$ParseException")
    }
    try {
    } catch (e: Exception) {
        println("${ParseException}")
    }
    try {
    } catch (e: Exception) {
        fun NumberFormatException() {}
    }
    try {
    } catch (e: Exception) {
        loop@ for (i in 1..2) break@loop
        InterruptedException@ for (i in 1..2) break@InterruptedException
    }
    try {
    } catch (e: Exception) {
        1 ParseException 2
    }
}

fun uses(other: Exception) {
    try {
    } catch (e: Exception) {
        println(e)
    }
    try {
    } catch (e: Exception) {
        println("failed: $e")
    }
    try {
    } catch (e: Exception) {
        println("failed: ${e.message}")
    }
    try {
    } catch (e: Exception) {
        println("failed: e")
    }
    try {
    } catch (e: Exception) {
        println("failed: \$e $other")
    }
    try {
    } catch (e: Exception) {
        foo(e = 1)
    }
    try {
    } catch (e: Exception) {
        foo(x = e)
    }
    try {
    } catch (e: Exception) {
        val x: e? = null
    }
    try {
    } catch (e: Exception) {
        other.e
    }
    try {
    } catch (e: Exception) {
        other.e()
    }
    try {
    } catch (e: Exception) {
        e()
    }
    try {
    } catch (e: Exception) {
        ::e
    }
    try {
    } catch (e: Exception) {
        e::class
    }
    try {
    } catch (e: Exception) {
        val e = 1
    }
    try {
    } catch (e: Exception) {
        fun e() {}
    }
    try {
    } catch (e: Exception) {
        listOf(1).forEach { e -> println() }
    }
    try {
    } catch (e: Exception) {
        return@e
    }
    try {
    } catch (e: Exception) {
        e@ for (i in 1..2) break@e
    }
    try {
    } catch (e: Exception) {
        this@e.foo()
    }
    try {
    } catch (e: Exception) {
        1 e 2
    }
    try {
    } catch (e: Exception) {
        other
    }
    try {
    } catch (e: Exception) {
        // e
    }
    try {
    } catch (e: Exception) {
        listOf(1).forEach { val f = { println(e) } }
    }
    try {
    } catch (e: Exception) {
        @e val x = 1
    }
    try {
    } catch (e: Exception) {
        e.printStackTrace()
    }
    try {
    } catch (e: Exception) {
        throw e
    }
    try {
    } catch (`this`: Exception) {
        println(this)
    }
    try {
    } catch (`this`: Exception) {
        println(this@uses)
    }
    try {
    } catch (`super`: Exception) {
        super.toString()
    }
    try {
    } catch (`this`: Exception) {
        println("$this")
    }
    try {
    } catch (`this`: Exception) {
        println(`this`)
    }
    try {
    } catch (e: Exception) {
        fun <T> g() where e : Any {}
    }
}

fun throws(other: Exception) {
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e?.message)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.cause?.message)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message!!)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.cause.message)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message + e.cause)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message, e.cause)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message, e)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException("failed: $e")
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException("failed: ${e.message}")
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException("failed: ${e}")
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.toString())
    }
    try {
    } catch (e: Exception) {
        throw e.cause
    }
    try {
    } catch (e: Exception) {
        throw e.cause ?: e
    }
    try {
    } catch (e: Exception) {
        throw e.cause!!
    }
    try {
    } catch (e: Exception) {
        throw e.cause ?: IllegalStateException()
    }
    try {
    } catch (e: Exception) {
        throw (e.cause)
    }
    try {
    } catch (e: Exception) {
        throw e.cause.cause
    }
    try {
    } catch (e: Exception) {
        throw wrap(e)
    }
    try {
    } catch (e: Exception) {
        throw wrap(e = other)
    }
    try {
    } catch (e: Exception) {
        throw wrap(x = e.message)
    }
    try {
    } catch (e: Exception) {
        throw other.e
    }
    try {
    } catch (e: Exception) {
        throw other.e.message
    }
    try {
    } catch (e: Exception) {
        throw other.wrap(e.message)
    }
    try {
    } catch (e: Exception) {
        throw e::class.java.newInstance()
    }
    try {
    } catch (e: Exception) {
        throw wrap(e::class)
    }
    try {
    } catch (e: Exception) {
        throw wrap(e as RuntimeException)
    }
    try {
    } catch (e: Exception) {
        throw wrap(1 as e)
    }
    try {
    } catch (e: Exception) {
        throw e() 
    }
    try {
    } catch (e: Exception) {
        throw wrap(e[0])
    }
    try {
    } catch (e: Exception) {
        throw wrap(e.message) { e.message }
    }
    try {
    } catch (e: Exception) {
        throw wrap(e.message) { e }
    }
    try {
    } catch (e: Exception) {
        throw wrap((e).message)
    }
    try {
    } catch (e: Exception) {
        throw wrap(e
            .message)
    }
    try {
    } catch (e: Exception) {
        println(other)
        throw IllegalStateException()
    }
    try {
    } catch (e: Exception) {
        println(e)
        throw IllegalStateException()
    }
    try {
    } catch (e: Exception) {
        println(e)
        throw IllegalStateException(e.message)
    }
    try {
    } catch (e: Exception) {
        println(e)
        if (other == e) throw IllegalStateException(e.message) else throw IllegalStateException(e)
    }
    try {
    } catch (e: Exception) {
        val f = { throw IllegalStateException(e.message) }
        throw IllegalStateException(e)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(run { throw IllegalStateException(e.message) })
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(run { throw IllegalStateException(e) })
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(e.message, run { throw IllegalStateException(e) })
    }
}

fun variables(other: Exception) {
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val cause = e
        throw IllegalStateException(cause)
    }
    try {
    } catch (e: Exception) {
        val message = e?.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message ?: "none"
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = "failed: ${e.message}"
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = e.cause.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = (e.message)
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = (e)
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message: String? = e.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message by lazy { e.message }
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        var message: String? = null
        message = e.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val (message, cause) = e
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = other.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        val cause = e
        throw IllegalStateException(message, cause)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        val detail = e.toString()
        throw IllegalStateException(message + detail)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(message, e)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(message, e.cause)
    }
    try {
    } catch (e: Exception) {
        // Declared after the throw: found all the same.
        throw IllegalStateException(message)
        val message = e.message
    }
    try {
    } catch (e: Exception) {
        // Only the first property of that name in a block counts.
        val message = "first"
        if (true) {
            val message = e.message
        }
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        if (true) {
            val message = e.message
        }
        val message = "second"
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        if (true) {
            val message = "inner first"
            throw IllegalStateException(message)
        }
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        listOf(1).forEach {
            if (it > 0) {
                throw IllegalStateException(message)
            }
        }
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(run { message })
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(run { val message = e.message; message })
    }
    try {
    } catch (e: Exception) {
        // The first answer for a name is remembered for later references to it.
        throw IllegalStateException(run { val message = e.message; message }, message)
    }
    try {
    } catch (e: Exception) {
        throw IllegalStateException(message, run { val message = e.message; message })
    }
    try {
    } catch (e: Exception) {
        val message = e
        throw IllegalStateException(run { val message = e.message; message }, message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(message = message)
    }
    try {
    } catch (e: Exception) {
        val IllegalStateException = e.message
        throw IllegalStateException()
    }
    try {
    } catch (e: Exception) {
        val `message` = e.message
        throw IllegalStateException(message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(`message`)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException("failed: $message")
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException("failed: ${message}")
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw IllegalStateException(other.message)
    }
    try {
    } catch (e: Exception) {
        val message = e.message
        throw message
    }
    try {
    } catch (e: Exception) {
        val cause = e.cause
        throw cause
    }
    try {
    } catch (e: Exception) {
        val wrapped = IllegalStateException(e)
        throw wrapped
    }
    try {
    } catch (e: Exception) {
        val wrapped = e.wrap()
        throw wrapped.again()
    }
}

val message = "outside"

fun outside() {
    val message = e.message
    try {
        val message = e.message
    } catch (e: Exception) {
        throw IllegalStateException(message)
    }
}

class Members {
    val message = e.message

    fun f() {
        try {
        } catch (e: Exception) {
            throw IllegalStateException(message)
        }
    }
}

fun nested() {
    try {
    } catch (e: Exception) {
        try {
        } catch (e: IllegalStateException) {
            println(e)
        }
    }
    try {
    } catch (e: Exception) {
        try {
        } catch (inner: IllegalStateException) {
            println(e)
        }
    }
    try {
    } catch (e: Exception) {
        try {
        } catch (inner: IllegalStateException) {
            throw IllegalStateException(e.message)
        }
        throw IllegalStateException(e)
    }
    try {
    } catch (e: Exception) {
        try {
        } catch (e: NumberFormatException) {
        }
    } finally {
        try {
        } catch (e: Exception) {
        }
    }
}

fun shapes() {
    val a = try { 1 } catch (e: Exception) { 2 }
    val b = try { 1 } catch (e: Exception) { e.hashCode() }
    try {
    } catch (e: Exception) {
    } catch (e: Error) {
        println(e)
    } catch (t: Throwable) {
    } finally {
    }
    try {
    } catch (@Suppress("x") e: Exception) {
    }
    try {
    } catch (/** doc */ e: Exception) {
    }
    try {
    } catch (/* comment */ e: Exception) {
    }
    try {
    } catch (
        e: Exception,
    ) {
    }
}

@Suppress("SwallowedException")
fun suppressed() {
    try {
    } catch (e: Exception) {
    }
}

fun suppressedAtParameter() {
    try {
    } catch (@Suppress("SwallowedException") e: Exception) {
    }
}
