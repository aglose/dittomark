package c4
import kotlinx.coroutines.CoroutineScope
fun CoroutineScope.nonSuspend() {}
suspend fun String.nonScope() {}
suspend fun noRecv() {}
