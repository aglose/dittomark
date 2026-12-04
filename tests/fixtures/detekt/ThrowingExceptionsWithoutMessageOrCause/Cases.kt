package cases

fun x() {
    IllegalArgumentException(IllegalArgumentException())
    IllegalArgumentException("foo")
    throw IllegalArgumentException()
}

fun test() {
    org.assertj.core.api.Assertions.assertThatIllegalArgumentException().isThrownBy { println() }
}

fun illegalArgumentException() {
    // no-op
}

fun test2() {
    illegalArgumentException()
}

fun defaults(cause: Throwable) {
    ArrayIndexOutOfBoundsException()
    Exception()
    IllegalArgumentException()
    IllegalMonitorStateException()
    IllegalStateException()
    IndexOutOfBoundsException()
    NullPointerException()
    RuntimeException()
    Throwable()
    Error()
    UnsupportedOperationException()
    NoSuchElementException()
    Exception("message")
    Exception(cause)
    Exception(message = "message")
    Exception { }
    Exception() { }
    Exception<Int>()
    Exception
    ::Exception
    java.lang.Exception()
    kotlin.Exception()
    cause.Exception()
    cause?.Exception()
    `Exception`()
    (Exception)()
    Exception()()
    Exception().printStackTrace()
    Exception ()
    Exception(
    )
    Exception(/* comment */)
    val e = RuntimeException()
    val f: () -> Throwable = { Throwable() }
    throw IllegalStateException(RuntimeException())
}

class MyException : Exception()

class Other : RuntimeException {
    constructor() : super()
}

val delegate: Exception by lazy { Exception() }

@Anno(Exception())
class Annotated(val e: Throwable = Throwable())

@Suppress("ThrowingExceptionsWithoutMessageOrCause")
fun suppressed() {
    throw IllegalArgumentException()
}
