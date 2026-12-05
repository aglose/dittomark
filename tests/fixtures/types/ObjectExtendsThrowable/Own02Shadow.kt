package own02

class Exception

object NotThrowable : Exception()

class Local {
    class Throwable
    object InScope : Throwable()
}

typealias T2 = Any

object ViaAny : T2()

@Suppress("ObjectExtendsThrowable")
object Suppressed : kotlin.Exception()

@Suppress("ObjectExtendsThrowable")
class SuppressedOuter {
    object Inner : kotlin.Exception()
}
