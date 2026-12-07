package c4
suspend fun work() {}
suspend fun f() { try { work() } catch (e: IllegalArgumentException) { } }
