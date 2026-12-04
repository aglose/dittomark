@file:Suppress("unused")
/* @see fileAnn */
package app.pkg

annotation class Ann
annotation class Ann2

/* @see enumParam */
enum class En(/* @see ep */ val x: Int) {
    /* @see entry */
    A(1) {
        /* @see entryFun */
        override fun f() {}
        /* @see entryProp */
        val p = 1
    },
    B(2) {
        override fun f() {}
    };
    /* @see enumCtor */
    constructor() : this(0)
    /* @see abstractF */
    abstract fun f()
}

/* @see funIface */
fun interface Fi {
    /* @see funIfaceM */
    fun m()
}

object Holder {
    /* @see nestedInObj */
    class Nested
    /* @see namedCompanionHolder */
    object Inner {
        /* @see innerConst */
        const val C = 1
    }
}

class Locals {
    init {
        /* @see initLocal */
        class InInit
    }
    val acc: Any
        get() {
            /* @see accLocal */
            class InAcc
            return InAcc()
        }
    constructor() {
        /* @see ctorLocal */
        class InCtor
    }
    fun w(x: Int) = when (x) {
        1 -> {
            /* @see whenLocal */
            class InWhen
            InWhen()
        }
        else -> run {
            val y = 1
            /* @see lambdaSecond */
            class Second
            Second()
        }
    }
}

@Ann
/* @see betweenAnn */
@Ann2
class Between

/* @see beforeAnns */
@Ann
@Ann2
class BeforeAnns

data class Data(val a: Int) {
    /* @see dataBody */
    fun body() {}
}

class Gen<T> {
    /* @see genFun */
    fun <R> map(f: (T) -> R): R? = null
}

/* @see ext */
fun <T> List<T>.second(): T = this[1]

/* @see suspendF */
suspend fun suspendF() {}

/* @see tailrec */
tailrec fun tr(n: Int): Int = if (n == 0) 0 else tr(n - 1)

/* @see deleg */
val deleg: Int by lazy { 1 }

/* @see varDeleg */
var varDeleg: Int by mutableMapOf<String, Any?>("varDeleg" to 1)

abstract class Abs {
    /* @see absVar */
    abstract var absVar: Int
    /* @see openVal */
    open val openVal: Int get() = 1
}

class Sub : Abs() {
    /* @see overrideVar */
    override var absVar: Int = 0
}
