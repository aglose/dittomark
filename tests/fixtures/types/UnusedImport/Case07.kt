package c7

import t05.tasks.success
import t05.tasks.failure
import t05.tasks.undefined

fun task(f: () -> Unit) = 1

/**
 *  Reference to [failure]
 */
class Test {
    /** Reference to [undefined]*/
    fun main() {
        task {
        } success {
        }
    }
}
