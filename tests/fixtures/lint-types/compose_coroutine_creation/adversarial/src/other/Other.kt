package other

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job

fun CoroutineScope.launch(tag: String, block: () -> Unit): Job? = null
fun async(block: () -> Unit) {}
fun go(block: () -> Unit) {}

typealias Scope = CoroutineScope

class LaunchHolder {
    fun launch(block: () -> Unit) {}
    operator fun invoke(block: () -> Unit) {}
}
