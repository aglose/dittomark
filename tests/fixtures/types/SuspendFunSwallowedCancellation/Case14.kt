package c14
suspend fun work() {}
@Suppress("SuspendFunSwallowedCancellation") suspend fun f() { runCatching { work() }; try { work() } catch (e: Exception) {} }
