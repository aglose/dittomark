package own03

import kotlin.error as fail

fun f(e: Exception, s: String) {
    fail(e)
    fail(s)
    error(e)
    kotlin.error(e)
}
