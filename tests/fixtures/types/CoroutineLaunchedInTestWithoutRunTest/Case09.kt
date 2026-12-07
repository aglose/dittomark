package c9
import kotlinx.coroutines.*
import org.junit.Test

class C {
    @Suppress("CoroutineLaunchedInTestWithoutRunTest")
    @Test
    fun suppressed() {
        CoroutineScope(Dispatchers.Default).launch { }
    }
}
