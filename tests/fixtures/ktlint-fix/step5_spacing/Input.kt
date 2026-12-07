package test.pkg

annotation class A1

annotation class A2

fun retSpace(x: Int) :Int {
    val y = x + 1
    return y
}

fun ext(x: Int) {
    println(x)
}

fun String . extFun (a: Int): Int {
    val n = length + a
    return n
}

fun String ? . nullExt (a: Int): Int {
    val n = (this?.length ?: 0) + a
    return n
}

fun takeSuspend(cb: suspend() -> Unit) {
    cb
}

fun takeSuspendMulti(cb: suspend   () -> Unit) {
    cb
}

@A1
@A2
public   open   class ModSpaced {
    @Suppress("ktlint:standard:function-return-type-spacing")
    fun suppressed() :Int {
        val x = 1
        return x
    }
}
