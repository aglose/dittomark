package c10

import kotlin.check as req

fun f(x: Int?) {
    req(x != null)
    req(x != null) { "m" }
}
