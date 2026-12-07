package c3
import kotlinx.coroutines.CancellationException
suspend fun work() {}
suspend fun f() { try { work() } catch (e: CancellationException) { } }
