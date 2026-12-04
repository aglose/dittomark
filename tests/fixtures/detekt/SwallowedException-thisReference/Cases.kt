fun c2() {
    try {} catch (e: Exception) { this }
    try {} catch (e: Exception) { super.foo() }
    try {} catch (`this`: Exception) { this }
    try {} catch (`super`: Exception) { super.foo() }
    try {} catch (`this`: Exception) { this@foo }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, this) }
}
