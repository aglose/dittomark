package c1
suspend fun work() {}
suspend fun f() { try { work() } catch (e: Exception) { } }
