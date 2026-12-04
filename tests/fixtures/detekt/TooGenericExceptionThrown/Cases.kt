package cases

fun main() {
    try {
        throw Throwable()
    } catch (e: ArrayIndexOutOfBoundsException) {
        throw Error()
    } catch (e: Error) {
        throw Exception()
    } catch (e: Exception) {
    } catch (e: IllegalMonitorStateException) {
    } catch (e: IndexOutOfBoundsException) {
        throw RuntimeException()
    } catch (e: Throwable) {
    } catch (e: RuntimeException) {
        throw NullPointerException()
    } catch (e: NullPointerException) {
    }
}

fun f() {
    try {
        throw Throwable()
    } catch (caught: Exception) {
        throw Error()
    }
}

fun g() { val ex = Exception() }

class MyException : Exception()
class Bar : Exception()

fun variants(a: Any, Exception: Throwable, list: List<Throwable>) {
    throw Exception("message")
    throw Exception("message", a)
    throw Exception
    throw Exception { }
    throw Exception<Int>()
    throw (Exception())
    throw java.lang.Exception()
    throw kotlin.Exception()
    throw a.Exception()
    throw Exception().initCause(a)
    throw Exception()()
    throw Exception[0]
    throw `Exception`()
    throw exception()
    throw MyException()
    throw Bar()
    throw IllegalStateException(Exception())
    throw Exception() as Throwable
    throw Exception() ?: Error()
    throw label@ Exception()
    throw if (a == null) Exception() else Error()
    throw
        RuntimeException()
    throw Throwable ()
    throw Exception(Exception(Error()))
    throw Error(run { throw Throwable() })
    val x = a ?: throw Exception()
    val l = { throw Error() }
    list.forEach { throw it }
    fun local(): Nothing = throw RuntimeException("local")
    throw [Exception]
    throw this
    throw Exception::class
    throw ::Exception
}

@Suppress("TooGenericExceptionThrown")
fun suppressed() {
    throw Exception()
}
