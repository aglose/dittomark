package c1
import kotlinx.coroutines.*
import org.junit.Test

class C {
    @Test
    fun testLaunch() {
        CoroutineScope(Dispatchers.Default).launch { }
    }
}
