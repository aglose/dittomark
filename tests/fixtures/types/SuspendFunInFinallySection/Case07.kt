package c7
suspend fun cleanup() {}
@Suppress("SuspendFunInFinallySection") suspend fun f() { try {} finally { cleanup() } }
