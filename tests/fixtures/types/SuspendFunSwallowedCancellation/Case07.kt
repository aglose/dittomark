package c7
import kotlinx.coroutines.*
suspend fun work() {}
suspend fun f() { try { work() } catch (e: Exception) { if (e is CancellationException) currentCoroutineContext().ensureActive() } }
