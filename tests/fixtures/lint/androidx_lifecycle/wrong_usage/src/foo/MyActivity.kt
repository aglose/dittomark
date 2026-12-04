package foo

import androidx.core.app.ComponentActivity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

class MyActivity : ComponentActivity() {
    fun onCreate() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }

    fun onStart() {
        GlobalScope.launch {
            lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }

    fun onResume() {
        GlobalScope.launch {
            helperMethod()
        }
    }

    suspend fun helperMethod() {
        repeatOnLifecycle(Lifecycle.State.STARTED) { }
    }
}
