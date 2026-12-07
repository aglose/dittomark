package c2
import kotlinx.coroutines.*
suspend fun cleanup() {}
suspend fun f() { try {} finally { withContext(Dispatchers.Default) { cleanup() } } }
