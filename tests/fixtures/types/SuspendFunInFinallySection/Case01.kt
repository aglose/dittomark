package c1
suspend fun cleanup() {}
suspend fun f() { try {} finally { cleanup() } }
