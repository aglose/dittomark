package c2
import kotlinx.coroutines.*
import org.junit.Test

class C {
    @Test
    fun testAsync() {
        @Suppress("OPT_IN_USAGE")
        GlobalScope.async { 1 }
    }
}
