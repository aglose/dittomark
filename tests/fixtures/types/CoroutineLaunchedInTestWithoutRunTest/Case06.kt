package c6
import kotlinx.coroutines.*
import kotlinx.coroutines.test.runTest
import org.junit.Test

class C {
    @Test
    fun testRunTestBlock() {
        runTest {
            CoroutineScope(Dispatchers.Default).launch { }
        }
    }
}
