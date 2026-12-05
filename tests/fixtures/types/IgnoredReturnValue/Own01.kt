package own01

import java.util.stream.Stream

annotation class CheckResult
annotation class CanIgnoreReturnValue

@CheckResult
fun checked(): Int = 1

fun seq(): Sequence<Int> = sequenceOf(1)
fun nullableSeq(): Sequence<Int>? = null
fun lambda(): () -> Unit = {}
fun suspending(): suspend () -> Unit = {}
fun javaStream() = Stream.of(1)
fun declaredStream(): Stream<Int> = Stream.of(1)

fun branches(b: Boolean, n: Int) {
    if (b) {
        checked()
    } else {
        seq()
    }
    if (b) checked() else seq()
    when (n) {
        1 -> checked()
        2 -> {
            seq()
        }
        else -> {}
    }
    val x = if (b) checked() else 2
    println(x)
}

fun tries() {
    try {
        checked()
    } catch (e: Exception) {
        seq()
    } finally {
        checked()
    }
    val y = try { checked() } finally { seq() }
    println(y)
}

fun lambdas(list: List<Int>) {
    list.forEach { checked() }
    list.map { checked() }
    run { checked() }
    val r = run { checked() }
    println(r)
    with(list) { seq() }
    list.apply { seq() }
    list.also { seq() }
    list.let { checked() }.toString()
    list.forEach {
        checked()
        println(it)
    }
}

fun types() {
    nullableSeq()
    lambda()
    suspending()
    javaStream()
    declaredStream()
    lambda()()
    checked().toString()
    println(checked())
    "${checked()}"
    checked() + 1
    (checked())
}

fun crossFile() {
    otherFileChecked()
}

class Holder {
    init {
        checked()
    }

    val p: Int
        get() {
            checked()
            return 1
        }

    fun loop() {
        for (i in 0..1) {
            seq()
        }
        while (false) {
            seq()
        }
    }

    @CanIgnoreReturnValue
    fun ignorable(): Sequence<Int> = seq()

    fun useIgnorable() {
        ignorable()
    }
}

fun lastOfBlockBody(): Unit {
    checked()
}

fun lastOfExpressionBody() = checked()

fun labelled() {
    run outer@{
        return@outer checked()
    }
    with(1) {
        return@with seq()
    }
}
