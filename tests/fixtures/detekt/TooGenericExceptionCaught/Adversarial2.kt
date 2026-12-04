package adv

fun c1() {
    try {} catch (/** doc */ e: Exception) {}
    try {} catch (/* c */ e: Exception) {}
    try {} catch (
        // line
        e: Exception) {}
    try {} catch (
        /** doc */
        // line
        e: Exception) {}
    try {} catch (
        // line
        /** doc */
        e: Exception) {}
    try {} catch (/** a */ /** b */ e: Exception) {}
    try {} catch (@Suppress("x") e: Exception) {}
    try {} catch (/** d */ @Suppress("x") e: Exception) {}
    try {} catch (e: @Suppress("x") Exception) {}
    try {} catch (e : Exception) {}
    try {} catch (e: Exception,) {}
    try {} catch (e: Exception /* c */) {}
    try {} catch (e: kotlin.Exception) {}
    try {} catch (e: Throwable?) {}
    try {} catch (e: `Exception`) {}
    try {} catch (_: Exception) {}
    try {} catch (ignored: Exception) {}
    try {} catch (`ignored`: Exception) {}
    try {} catch (expectedFoo: Exception) {}
    try {} catch (Ignored: Exception) {}
    try {} catch (__: Exception) {}
    try {} catch (e: Exception) { throw e }
    try {} catch (e: Error) { e.printStackTrace() }
    try {} catch (e: RuntimeException) {} catch (e: Throwable) {}
    try {} catch (e: IndexOutOfBoundsException) {} finally {}
    try {} catch (e: Exception) {}
}
val c2 = try { 1 } catch (e: Exception) { 2 }
class C3 {
    init { try {} catch (e: Exception) {} }
    val p get() = try { 1 } catch (e: Exception) { 2 }
}
