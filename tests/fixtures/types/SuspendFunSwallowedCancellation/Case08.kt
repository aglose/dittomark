package c8
suspend fun work() {}
suspend fun f() { runCatching { work() } }
