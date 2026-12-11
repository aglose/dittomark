// Issue 45: a short template and a named argument hold a name reference.
fun f() {
    try {} catch (e: Exception) { println("failed: $e $this ${e}") }
    foo(e = 1)
}
