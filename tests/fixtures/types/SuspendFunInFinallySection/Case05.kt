package c5
fun nonSuspend() {}
suspend fun f() { try {} finally { nonSuspend() } }
