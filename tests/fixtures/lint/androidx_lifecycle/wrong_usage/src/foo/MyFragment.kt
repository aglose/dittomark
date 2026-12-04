package foo

import androidx.fragment.app.Fragment
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

// The detector's own tests: called directly, and from a helper.
class MyFragment : Fragment() {
    fun onCreateView() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }

    fun onStart() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }

    fun onResume() {
        GlobalScope.launch {
            helperMethod()
        }
    }

    suspend fun helperMethod() {
        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { }
    }
}
