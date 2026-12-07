package c2
suspend fun work() {}
suspend fun f() { try { work() } catch (e: Throwable) { println(e) } }
