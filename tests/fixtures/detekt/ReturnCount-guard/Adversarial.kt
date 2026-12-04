@file:Suppress("unused")

package fixtures.returncount.adversarial

annotation class Ann

open class Base {
    open fun foo(): Int = 0
    open val prop: Int = 0
}

fun cond(): Boolean = true
fun <T> id(t: T): T = t
fun nullable(): Int? = null

// ---- anonymous functions: where they are reported ----

val anon = fun(a: Int): Int {
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

val anonAnnotated = @Ann fun(a: Int): Int {
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

val anonLabeled = l@ fun(a: Int): Int {
    if (a == 1) return@l 1
    if (a == 2) return@l 2
    return 3
}

val anonExtension = fun Int.(): Int {
    if (this == 1) return 1
    if (this == 2) return 2
    return 3
}

val anonParen = (fun(a: Int): Int {
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
})

fun takesFun() {
    id(fun(a: Int): Int {
        if (a == 1) return 1
        if (a == 2) return 2
        return 3
    })
    listOf(1).map(fun(a): Int {
        if (a == 1) return 1
        if (a == 2) return 2
        return 3
    })
}

// ---- what belongs to the function ----

fun nestedOwners(a: Int): Int {
    val o = object : Base() {
        override val prop: Int
            get() {
                return 1
            }
        var p2: Int = 0
            set(value) {
                if (value == 0) return
                field = value
            }

        init {
            if (a == 0) return 0
        }

        override fun foo(): Int {
            return 1
        }
    }
    return 2
}

fun localClassCtor(a: Int): Int {
    class Local {
        constructor() {
            return
        }

        constructor(x: Int) {
            if (x == 0) return
        }

        val lazyVal by lazy { return@lazy 1 }
    }
    return 2
}

fun nestedDefault(a: Int): Int {
    fun inner(x: Int = run { return 1 }): Int {
        return x
    }
    if (a == 0) return 0
    return inner()
}

fun ownDefault(a: Int = run { return@run 1 }, b: Int = id(1)): Int {
    if (a == 0) return 0
    return b
}

fun inTemplate(a: Int): String {
    val s = "${if (a == 0) return "zero" else "x"} ${if (a == 1) return "one" else "y"}"
    return s
}

fun inOperators(a: Int?): Int {
    val x = a ?: return 0
    cond() && return 1
    cond() || return 2
    return x
}

fun inTry(a: Int): Int {
    try {
        return 1
    } catch (e: IllegalStateException) {
        return 2
    } finally {
        if (a == 0) return 3
    }
}

fun inWhen(a: Int): Int {
    when (a) {
        1 -> return 1
        2 -> return 2
        else -> {}
    }
    return when {
        a > 3 -> return 3
        else -> 4
    }
}

fun inLoops(a: Int): Int {
    for (i in 0..a) return i
    while (cond()) return 1
    do return 2 while (cond())
    return 3
}

fun oneLine(a: Int): Int { if (a == 1) return 1; if (a == 2) return 2; return 3 }

fun expressionRun(a: Int): Int = run {
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

fun expressionLambda(a: Int) = {
    if (a == 1) return@expressionLambda
    if (a == 2) return@expressionLambda
}

val accessor: Int
    get() {
        if (cond()) return 1
        if (cond()) return 2
        return 3
    }

val accessorWithFun: Int
    get() {
        fun inner(a: Int): Int {
            if (a == 1) return 1
            if (a == 2) return 2
            return 3
        }
        return inner(1)
    }

class Ctor {
    constructor(a: Int) {
        if (a == 1) return
        if (a == 2) return
        return
    }

    init {
        fun inInit(a: Int): Int {
            if (a == 1) return 1
            if (a == 2) return 2
            return 3
        }
    }
}

// ---- labels and lambdas ----

fun labeledSelf(a: Int): Int {
    if (a == 1) return@labeledSelf 1
    if (a == 2) return@labeledSelf 2
    return@labeledSelf 3
}

fun lambdaLabels(a: List<Int>): Int {
    a.forEach {
        if (it == 1) return@forEach
        if (it == 2) return@forEach
        if (it == 3) return@lambdaLabels 3
        if (it == 4) return 4
    }
    return 0
}

fun lambdaInObject(a: List<Int>): Int {
    val o = object {
        val p: Int
            get() {
                a.forEach { if (it == 1) return@forEach }
                return 1
            }

        init {
            a.forEach { if (it == 1) return@forEach }
        }
    }
    run {
        val o2 = object {
            val q: Int
                get() {
                    return@lambdaInObject 5
                }
        }
        val f = fun(): Int {
            return@run 1
        }
    }
    return 2
}

fun afterLambda(a: List<Int>): Int {
    a.forEach { println(it) }
    if (a.isEmpty()) return@afterLambda 1
    a.forEach lit@{ if (it == 0) return@lit }
    if (a.size == 1) return@afterLambda 2
    return 3
}

fun nestedLambdas(a: List<Int>): Int {
    a.forEach outer@{ x ->
        a.forEach inner@{ y ->
            if (x == y) return@inner
            if (x > y) return@outer
        }
        if (x == 0) return@outer
    }
    return 0
}

// ---- guard clauses ----

fun guardAnnotated(a: Int?): Int {
    @Suppress("X") if (a == null) return 0
    @Ann @Suppress("Y") a ?: return 1
    @Ann
    if (a == 2) return 2
    if (a == 3) return 3
    return 4
}

fun guardLabeled(a: Int?): Int {
    l@ if (a == null) return 0
    if (a == 3) return 3
    return 4
}

fun guardParen(a: Int?): Int {
    (if (a == null) return 0)
    if (a == 3) return 3
    return 4
}

fun guardParenElvis(a: Int?): Int {
    (a ?: return 0)
    id(a ?: return 1)
    id(id(a) ?: return 2)
    println("${a ?: return 3}")
    if (a == 3) return 3
    return 4
}

fun guardElvisChain(a: Int?, b: Int?): Int {
    a ?: b ?: return 0
    a ?: return 1 ?: b
    if (a == 3) return 3
    return 4
}

fun guardElvisTwo(a: Int?, b: Int?): Int {
    id(a ?: return 0) + id(b ?: return 1)
    if (a == 3) return 3
    return 4
}

fun guardElvisRun(a: Int?): Int {
    a ?: run { return 0 }
    if (a == 3) return 3
    return 4
}

fun guardElvisParenReturn(a: Int?): Int {
    a ?: (return 0)
    if (a == 3) return 3
    return 4
}

fun guardReturnElvis(a: Int?): Int {
    if (a == 1) return 1
    if (a == 2) return 2
    return a ?: return 0
}

fun guardConditionReturn(a: List<Int>): Int {
    if (a.any { return@any true }) return 0
    if (a.isEmpty()) return 3
    return 4
}

fun guardConditionElvis(a: Boolean?): Int {
    if (a ?: return 0) return 1
    if (a) return 3
    return 4
}

fun guardBlockLast(a: Int): Int {
    if (a == 0) {
        println()
        return 0
    }
    if (a == 1) {
        return 1
        println()
    }
    if (a == 3) return 3
    return 4
}

fun guardNestedIf(a: Int): Int {
    if (a == 0) {
        if (a == 1) return 1
    }
    if (a == 3) return 3
    return 4
}

fun guardElse(a: Int): Int {
    if (a == 0) return 0 else println()
    if (a == 3) return 3
    return 4
}

fun guardEmptyElse(a: Int): Int {
    if (a == 0) return 0 else {}
    if (a == 3) return 3
    return 4
}

fun guardElseIf(a: Int): Int {
    if (a == 0) return 0 else if (a == 1) return 1
    if (a == 3) return 3
    return 4
}

fun guardThrow(a: Int): Int {
    if (a == 0) throw IllegalStateException()
    if (a == 3) return 3
    if (a == 5) return 5
    return 4
}

fun guardThenLocal(a: Int?): Int {
    if (a == null) return 0
    val b = a + 1
    var c = b
    val (d, e) = Pair(1, 2)
    if (a == 3) return 3
    return 4
}

fun guardLocalFun(a: Int?): Int {
    fun local(x: Int?): Int {
        val y = x ?: return 0
        return y
    }
    if (a == null) return 0
    if (a == 3) return 3
    return 4
}

fun guardLocalFunNoElvis(a: Int?): Int {
    fun local(x: Int?): Int {
        return 0
    }
    if (a == null) return 0
    if (a == 3) return 3
    return 4
}

fun guardLambdaStatement(a: Int?): Int {
    run { a ?: return 0 }
    if (a == null) return 0
    if (a == 3) return 3
    return 4
}

fun guardWhen(a: Int?): Int {
    when (a) {
        null -> return 0
    }
    if (a == 3) return 3
    return 4
}

fun guardEmptyThen(a: Int): Int {
    if (a == 0) {}
    if (a == 3) return 3
    if (a == 5) return 5
    return 4
}

fun guardSemicolonThen(a: Int): Int {
    if (a == 0) ;
    if (a == 3) return 3
    if (a == 5) return 5
    return 4
}

fun guardLabeledReturn(a: Int): Int {
    if (a == 0) return@guardLabeledReturn 0
    if (a == 3) return@guardLabeledReturn 3
    println()
    if (a == 5) return@guardLabeledReturn 5
    return 4
}

fun guardComment(a: Int): Int {
    if (a == 0) { // why
        return 0 // because
        /* trailing */
    }
    // between
    if (a == 3) return 3
    return 4
}

class Sub : Base() {
    override fun foo(): Int {
        super.foo()
        if (cond()) return 1
        super.prop
        if (cond()) return 2
        super<Base>.foo()
        if (cond()) return 3
        return 4
    }

    fun chained(): Int {
        super.foo().toString()
        if (cond()) return 1
        if (cond()) return 2
        return 4
    }

    fun safe(): Int {
        super?.foo()
        if (cond()) return 1
        if (cond()) return 2
        return 4
    }

    fun thisCall(): Int {
        this.foo()
        if (cond()) return 1
        if (cond()) return 2
        return 4
    }

    fun superAssign(): Int {
        val x = super.foo()
        if (cond()) return 1
        if (cond()) return 2
        return 4
    }

    fun superLabeled(): Int {
        super@Sub.foo()
        if (cond()) return 1
        if (cond()) return 2
        return 4
    }

    override fun equals(other: Any?): Boolean {
        if (other == null) return false
        if (other === this) return true
        return false
    }

    fun `equals`(a: Int): Boolean {
        if (a == 1) return false
        if (a == 2) return true
        return false
    }

    fun equalsNot(a: Int): Boolean {
        if (a == 1) return false
        if (a == 2) return true
        return false
    }

    fun test(a: Int): Boolean {
        if (a == 1) return false
        if (a == 2) return true
        return false
    }

    operator fun <T : Any> T?.plus(a: Int): Boolean {
        if (a == 1) return false
        if (a == 2) return true
        return false
    }

    @Suppress("ReturnCount")
    fun suppressed(a: Int): Boolean {
        if (a == 1) return false
        if (a == 2) return true
        return false
    }

    companion object {
        fun `in companion`(a: Int): Boolean {
            if (a == 1) return false
            if (a == 2) return true
            return false
        }
    }
}

interface Iface {
    fun withDefault(a: Int): Int {
        if (a == 1) return 1
        if (a == 2) return 2
        return 3
    }
}

enum class En {
    A {
        override fun f(a: Int): Int {
            if (a == 1) return 1
            if (a == 2) return 2
            return 3
        }
    };

    abstract fun f(a: Int): Int
}
