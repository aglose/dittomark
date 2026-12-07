package c14
@OptIn(kotlinx.coroutines.ExperimentalCoroutinesApi::class)
class GoodRecoverableException(val extra: Int) : Exception(), kotlinx.coroutines.CopyableThrowable<GoodRecoverableException> {
    override fun createCopy(): GoodRecoverableException? = null
}
class GoodStdlibRecoverable(val extra: Int) : Exception(), kotlin.coroutines.debug.StackTraceRecoverable<GoodStdlibRecoverable> {
    override fun copyForStackTraceRecovery(): GoodStdlibRecoverable? = null
}
