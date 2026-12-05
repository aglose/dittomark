package test.pkg

import androidx.annotation.CheckResult

class Value {
    @CheckResult
    fun get(): Int = 1

    @CheckResult
    fun orNull(): Int? = null
}

fun interface Action {
    fun act()
}

fun interface Producer {
    fun produce(): Int
}

fun takesUnit(block: () -> Unit) = block()

fun takesInt(block: () -> Int) = block()

fun <R> takesR(block: () -> R): R = block()

fun takesAction(action: Action) = action.act()

fun takesProducer(producer: Producer) = producer.produce()

fun takesSuspend(block: suspend () -> Unit) {
}

fun takesReceiver(block: Value.() -> Unit) {
}

fun takesParam(block: (Value) -> Unit) {
}

fun takesNullable(block: (() -> Unit)?) {
}

fun lambdas(v: Value, list: List<Int>) {
    takesUnit { v.get() }
    takesUnit {
        v.get()
        v.get()
    }
    takesUnit({ v.get() })
    takesInt { v.get() }
    takesInt {
        v.get()
        v.get()
    }
    takesR { v.get() }
    takesR<Unit> { v.get() }
    takesAction { v.get() }
    takesProducer { v.get() }
    takesSuspend { v.get() }
    takesReceiver { get() }
    takesParam { it.get() }
    takesParam { value -> value.get() }
    takesNullable { v.get() }
    list.forEach { v.get() }
    list.map { v.get() }
    list.filter { v.get() > it }
    list.forEachIndexed { _, _ -> v.get() }
    Runnable { v.get() }
    Thread { v.get() }.start()
    val unitLambda: () -> Unit = { v.get() }
    val intLambda: () -> Int = { v.get() }
    val inferred = { v.get() }
    val twoStatements = {
        v.get()
        v.get()
    }
    unitLambda()
    intLambda()
    inferred()
    twoStatements()
    takesUnit {
        if (list.isEmpty()) v.get()
    }
    takesUnit {
        if (list.isEmpty()) v.get() else v.get()
    }
    takesInt {
        if (list.isEmpty()) v.get() else 2
    }
    takesUnit {
        takesUnit { v.get() }
    }
    takesInt {
        takesUnit { v.get() }
        1
    }
}

fun whens(v: Value, n: Int) {
    when (n) {
        1 -> {
            v.get()
            v.get()
        }
        2 -> if (n > 1) v.get()
        3 -> {
            if (n > 1) {
                v.get()
            }
        }
        4 -> try {
            v.get()
        } finally {
        }
        else -> v.get()
    }
    val used = when (n) {
        1 -> {
            v.get()
            v.get()
        }
        else -> v.get()
    }
    println(used)
    when {
        n > 1 -> v.get()
        v.get() > 1 -> {
        }
    }
}

fun others(v: Value, n: Int) {
    label@ v.get()
    v.orNull() ?: v.get()
    v.orNull() ?: return
    n > 1 && v.get() > 1
    v.get().also { }
    v.get()
        .toString()
    @Suppress("unused") v.get()
    @Deprecated("x") v.get()
    fun local() {
        v.get()
    }
    fun localInt(): Int {
        v.get()
        return 1
    }
    val anonymous = fun() {
        v.get()
    }
    val anonymousTwo = fun() {
        v.get()
        v.get()
    }
    val obj = object : Runnable {
        override fun run() {
            v.get()
        }
    }
    local()
    localInt()
    anonymous()
    anonymousTwo()
    obj.run()
    v.run { get() }
    v.apply { get() }
    v.also { it.get() }
    v.let { it.get() }
    with(v) { get() }
    synchronized(v) { v.get() }
    repeat(2) { v.get() }
    if (n > 1) {
        v.get()
    } else if (n > 2) {
        v.get()
    } else v.get()
    if (n > 1) return
    v.get()
}

fun expressionIf(v: Value, flag: Boolean) = if (flag) v.get() else 0

fun expressionWhen(v: Value, flag: Boolean) = when (flag) {
    true -> v.get()
    else -> {
        v.get()
        0
    }
}

fun expressionTry(v: Value) = try {
    v.get()
} catch (e: Exception) {
    v.get()
    0
}

fun unitIf(v: Value, flag: Boolean): Unit = if (flag) { v.get(); Unit } else Unit

fun lastIf(v: Value, flag: Boolean) {
    if (flag) {
        v.get()
    } else {
        v.get()
    }
}

fun lastWhen(v: Value, flag: Boolean) {
    when (flag) {
        true -> v.get()
        else -> {
            v.get()
        }
    }
}

fun lastTry(v: Value) {
    try {
        v.get()
    } catch (e: Exception) {
        v.get()
    }
}

fun lastLoop(v: Value, list: List<Int>) {
    for (i in list) {
        v.get()
    }
}

fun returnsIf(v: Value, flag: Boolean): Int {
    return if (flag) {
        v.get()
        v.get()
    } else {
        v.get()
    }
}

class Holder(private val v: Value) {
    val lazyValue by lazy { v.get() }
    val listener = Runnable { v.get() }
    val block: () -> Unit = { v.get() }

    fun reference() {
        takesInt(v::get)
        v::get
    }
}
