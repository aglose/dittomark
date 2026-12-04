package foo

import androidx.appcompat.app.AppCompatActivity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.launch

// A helper reached from onStart is not walked again from onResume; onResume reached from onStart
// is walked from both.
class Visits : AppCompatActivity() {
    override fun onStart() {
        super.onStart()
        helper()
        this.other()
        onResume()
    }

    override fun onResume() {
        super.onResume()
        helper()
        lifecycleScope.launch {
            listOf(1).forEach { _ -> lifecycle.repeatOnLifecycle(Lifecycle.State.RESUMED) { } }
        }
    }

    fun helper() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        deeper()
    }

    fun other() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.CREATED) { } }
    }

    private fun deeper() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    fun notCalled() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    override fun onPause() {
        super.onPause()
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class Anonymous {
    val a = object : AppCompatActivity() {
        override fun onStart() {
            super.onStart()
            lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        }
    }
}

// Not a Fragment or an activity.
class Plain : androidx.lifecycle.LifecycleOwner {
    override val lifecycle: Lifecycle get() = TODO()
    fun onStart() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}
