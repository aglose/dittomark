package own.cases

class Holder(val v: Int) {
    init {
        val inInit = 1
    }

    val withGetter: Int
        get() {
            val inGetter = 2
            return v
        }

    fun assignedOnly() {
        var assigned = 1
        assigned = 2
    }

    fun incremented() {
        var counter = 0
        counter++
    }

    fun invoked() {
        val f = { println("x") }
        f()
    }

    fun invokedWithArgs() {
        val g: (Int) -> Unit = { println(it) }
        g(1)
    }

    fun delegated() {
        val lazyValue by lazy { 1 }
    }

    fun delegatedUsed() {
        val lazyUsed by lazy { 1 }
        println(lazyUsed)
    }

    fun caught() {
        try {
            println()
        } catch (e: Exception) {
        }
    }

    fun underscore() {
        val (_, second) = 1 to 2
        val pairs = listOf(1 to 2)
        for ((_, b) in pairs) {
        }
        pairs.forEach { (_, d) -> }
    }

    fun template() {
        val inTemplate = 1
        println("$inTemplate")
    }

    fun namedArgument() {
        val v = 1
        Holder(v = 3)
    }

    fun namedArgumentUsed() {
        val w = 1
        named(w = w)
    }

    fun named(w: Int) = w

    fun memberSameName() {
        val v = 2
        println(this.v)
    }

    fun shadowedInLambda() {
        val s = 1
        listOf(2).forEach { s -> println(s) }
    }

    fun usedInLocalFunction() {
        val captured = 1
        fun local() = captured
        local()
    }

    fun usedInLocalClass() {
        val capturedByClass = 1
        class Local {
            fun get() = capturedByClass
        }
        Local().get()
    }

    fun usedInObject() {
        val capturedByObject = 1
        val o = object {
            fun get() = capturedByObject
        }
        o.get()
    }

    fun whenSubject(x: Any) {
        when (val subject = x.hashCode()) {
            1 -> println()
        }
    }

    fun whenSubjectUsed(x: Any) {
        when (val subjectUsed = x.hashCode()) {
            1 -> println(subjectUsed)
        }
    }

    fun classLiteral() {
        val forClass = "a"
        println(forClass::class)
    }

    fun nestedLambdas() {
        listOf(1).forEach {
            val inner = it
            listOf(2).forEach { val innerUnused = it }
            println(inner)
        }
    }

    fun loopIndexOnly() {
        for (i in 0..2) {
            for (j in 0..2) println(i)
        }
    }

    fun shadowing() {
        val sh = 1
        run {
            val sh = 2
            println(sh)
        }
    }

    fun ifBranch(c: Boolean) {
        if (c) {
            val inIf = 1
        }
    }
}

val topLevel = 1

object Obj {
    private val member = 1
}

fun objectLiteralMember() {
    val o = object {
        val notLocal = 1
        fun f() {
            val localInLiteral = 1
        }
    }
    println(o)
}

fun selfReference() {
    val recursive: () -> Unit = { println() }
    recursive()
}
