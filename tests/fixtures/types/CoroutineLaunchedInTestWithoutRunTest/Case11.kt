package c11
import kotlinx.coroutines.*
import org.junit.Test

class C {
    @Test
    fun safeCall(scope: CoroutineScope?) {
        scope?.launch { }
    }
}
