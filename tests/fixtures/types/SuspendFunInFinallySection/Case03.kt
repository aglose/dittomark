package c3
import kotlinx.coroutines.*
suspend fun cleanup() {}
suspend fun f() { try {} finally { withContext(NonCancellable) { cleanup() } } }
