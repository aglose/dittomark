package c5
import kotlinx.coroutines.*
import kotlinx.coroutines.test.runTest
import org.junit.Test

class C {
    @Test
    fun testRunTestExpr() = runTest {
        CoroutineScope(Dispatchers.Default).launch { }
    }
}
