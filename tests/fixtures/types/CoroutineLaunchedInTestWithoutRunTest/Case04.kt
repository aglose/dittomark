package c4
import kotlinx.coroutines.*
import org.junit.Test

class C {
    @Test
    fun testHelper() {
        helper()
    }
    private fun helper() {
        CoroutineScope(Dispatchers.Default).launch { }
    }
}
