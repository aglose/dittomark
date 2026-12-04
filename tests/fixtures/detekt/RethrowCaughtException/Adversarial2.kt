package adv

fun r1() {
    try {} catch (e: IllegalStateException) { /** doc */ throw e }
    try {} catch (e: IllegalStateException) { /* c */ throw e }
    try {} catch (e: IllegalStateException) { ; throw e }
    try {} catch (e: IllegalStateException) { @Suppress("x") throw e }
    try {} catch (e: IllegalStateException) { l@ throw e }
    try {} catch (`e`: IllegalStateException) { throw `e` }
    try {} catch (`e`: IllegalStateException) { throw e }
    try {} catch (e: IllegalStateException) { throw (e) }
    try {} catch (e: IllegalStateException) { throw e; foo() }
    try {} catch (e: IllegalStateException) { throw e /* c */ }
    try {} catch (e: IllegalStateException) { throw e!! }
    try {} catch (e: IllegalStateException) {
        throw e
    } catch (e: Exception) {
        throw e
    } catch (t: Throwable) {
        throw t
    }
    try {} catch (e: IllegalStateException) {
        throw e
    } catch (e: Exception) {
        foo()
    } catch (t: Throwable) {
        throw t
    } finally {
        throw Exception()
    }
    val x = try { 1 } catch (e: Exception) { throw e }
    try {} catch (e: IllegalStateException) { run { throw e } }
    try {} catch (e: IllegalStateException) { if (true) throw e }
    try {} catch (e: IllegalStateException) {
        try {} catch (f: Exception) { throw f }
        throw e
    }
    try {} catch (e: IllegalStateException) { throw e } finally {}
    try {} catch (e: IllegalStateException) { /** a */ /** b */ throw e }
    try {} catch (e: IllegalStateException) {
        /**
         * doc
         */
        throw e
    }
    try {} catch (e: IllegalStateException) { // c
        throw e
    }
    try {} catch (e: IllegalStateException) { throw e
    }
    try {} catch (e: IllegalStateException) {
        /** doc */
        val x = 1
        throw e
    }
    try {} catch (e: IllegalStateException) { throw e; /** after */ }
}
