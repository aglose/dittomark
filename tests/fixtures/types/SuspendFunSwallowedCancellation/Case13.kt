package c13
suspend fun work() {}
fun takeSuspend(block: suspend () -> Unit) {}
fun f() { takeSuspend { try { work() } catch (e: Exception) {} } }
