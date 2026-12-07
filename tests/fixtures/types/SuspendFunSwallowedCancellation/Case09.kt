package c9
suspend fun work() {}
suspend fun f() { runCatching { 1.let { work() } } }
