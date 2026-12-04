package p6

fun f() {
    try { f() } catch (_: Exception) {}
    try { f() } catch (ignored: Exception) {}
    try { f() } catch (e: Exception) {}
    try { f() } catch (`e`: Exception) {}
    try { f() } catch (a: Exception, b: Exception) {}
    try { f() } catch () {}
}
