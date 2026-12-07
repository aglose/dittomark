package c4
import kotlinx.coroutines.*
suspend fun cleanup() {}
suspend fun f() { try {} finally { withContext(NonCancellable + Dispatchers.Default) { cleanup() } } }
