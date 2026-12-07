package c12
import kotlin.coroutines.coroutineContext
suspend fun f() { try { val c = coroutineContext } catch (e: Exception) {} }
