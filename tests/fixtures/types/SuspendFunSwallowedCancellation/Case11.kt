package c11
fun nonSuspend() {}
fun f1() { try { nonSuspend() } catch (e: Exception) {} }
suspend fun f2() { try { nonSuspend() } catch (e: Exception) {} }
