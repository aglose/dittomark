package c12
import kotlinx.coroutines.*
import org.junit.Test

class C {
    // comment before test
    @Test
    fun withComment() {
        CoroutineScope(Dispatchers.Default).launch { }
    }
}
