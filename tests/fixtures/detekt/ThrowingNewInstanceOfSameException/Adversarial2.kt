package adv

fun s1() {
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e) }
    try {} catch (e: IllegalStateException) { run { throw IllegalStateException(e) } }
    try {} catch (e: IllegalStateException) { throw (IllegalStateException(e)) }
    try {} catch (e: java.lang.IllegalStateException) { throw java.lang.IllegalStateException(e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(cause = e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException { e } }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e /* c */) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(/* c */ e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException( e ) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e,) }
    try {} catch (e: IllegalStateException?) { throw IllegalStateException?(e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(*e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e, e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException<Int>(e) }
    try {} catch (`e`: IllegalStateException) { throw IllegalStateException(e) }
    try {} catch (`e`: IllegalStateException) { throw IllegalStateException(`e`) }
    try {} catch (e: `IllegalStateException`) { throw `IllegalStateException`(e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e)!! }
    try {} catch (e: IllegalStateException) {
        throw IllegalStateException("x")
        throw IllegalStateException(e)
        throw IllegalStateException(e)
    }
    try {} catch (e: IllegalStateException) {
        try {} catch (f: Exception) { throw Exception(f) }
    }
    try {} catch (e: IllegalStateException) {
        try {} finally { try {} catch (f: Exception) { throw Exception(f) } }
    }
    try {
        try {} catch (f: Exception) { throw Exception(f) }
    } catch (e: IllegalStateException) {
    } finally {
        try {} catch (f: Exception) { throw Exception(f) }
    }
    try {} catch (e: IllegalStateException) { val x = object { fun g() { throw IllegalStateException(e) } } }
    try {} catch (e: @A IllegalStateException) { throw @A IllegalStateException(e) }
    try {} catch (e: IllegalStateException) { throw IllegalStateException(e)() }
}
