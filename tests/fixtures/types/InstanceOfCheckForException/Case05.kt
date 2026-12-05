package c5

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive


suspend fun x() {
    try {
    } catch(e: Exception) {
        if (e is CancellationException) currentCoroutineContext().ensureActive()
    }
}
