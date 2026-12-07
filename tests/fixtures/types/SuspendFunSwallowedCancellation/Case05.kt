package c5
suspend fun work() {}
suspend fun f() { try { work() } catch (e: Exception) { throw e } }
