package adv

fun s1() {
    try {} catch (@Suppress("TooGenericExceptionCaught", "SwallowedException") e: Exception) {}
    try {} catch (@Suppress("SwallowedException") e: Exception) {}
    try {} finally { @Suppress("ThrowingExceptionFromFinally") throw IllegalStateException("x") }
    try {} finally { @Suppress("TooGenericExceptionThrown") throw Exception("x") }
    try {} catch (e: IllegalStateException) { @Suppress("RethrowCaughtException") throw e }
    @Suppress("NotImplementedDeclaration") TODO()
    try {} catch (e: Exception) { @Suppress("PrintStackTrace") e.printStackTrace() }
    try {} catch (e: Exception) { (@Suppress("PrintStackTrace") e).printStackTrace() }
    @Suppress("ThrowingExceptionsWithoutMessageOrCause") val x = Exception()
    val y = @Suppress("ThrowingExceptionsWithoutMessageOrCause") Exception()
    try {} catch (e: IllegalStateException) { @Suppress("ThrowingNewInstanceOfSameException") throw IllegalStateException(e) }
}
class S2 {
    @Suppress("ExceptionRaisedInUnexpectedLocation")
    override fun toString(): String = throw IllegalStateException("x")
    override fun hashCode(): @Suppress("ExceptionRaisedInUnexpectedLocation") Int = throw IllegalStateException("x")
}
object S3 {
    @JvmStatic
    fun main(@Suppress("ThrowingExceptionInMain") args: Array<String>) { throw IllegalStateException("x") }
}
