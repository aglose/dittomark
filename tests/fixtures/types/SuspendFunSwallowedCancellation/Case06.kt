package c6
suspend fun work() {}
suspend fun f() { try { work() } catch (e: Exception) { println(e); throw e } }
