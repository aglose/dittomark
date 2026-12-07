package c3
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.*
import org.junit.Test

class C {
    @Test
    fun testLaunchIn(flow: Flow<Int>, scope: CoroutineScope) {
        flow.launchIn(scope)
    }
}
