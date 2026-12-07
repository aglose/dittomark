package c6
suspend fun cleanup() {}
fun launchLike(b: suspend () -> Unit) {}
suspend fun f() { try {} finally { launchLike { cleanup() } } }
