package c10
import kotlinx.coroutines.*
suspend fun work() {}
fun nonInline(block: suspend () -> Unit) {}
suspend fun f() { runCatching { nonInline { work() } } }
