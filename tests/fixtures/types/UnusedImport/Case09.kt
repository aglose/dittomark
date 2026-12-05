package c9

import t06.tasks.success
import t06.tasks.failure
import t06.tasks.undefined

fun task(f: () -> Unit) = 1

/**
 * Reference [undefined][failure]
 */
fun main() {
    task {
    } success {
    }
}
