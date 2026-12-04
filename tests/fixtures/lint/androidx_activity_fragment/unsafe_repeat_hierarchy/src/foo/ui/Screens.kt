package foo.ui

import android.os.Bundle
import android.view.View
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import com.google.android.material.bottomsheet.BottomSheetDialogFragment
import androidx.preference.PreferenceFragmentCompat
import androidx.navigation.fragment.NavHostFragment
import androidx.fragment.app.ListFragment
import foo.base.*
import foo.base.Outer.NestedFragment
import kotlinx.coroutines.launch

class S1 : BaseFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S2 : BaseDialog() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S3 : Deeper(), Listener {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S4 : Secondary() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S5 : NestedFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S6 : AliasFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S7 : AliasDialog() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S8 : BottomSheetDialogFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S9 : PreferenceFragmentCompat() {
    override fun onCreatePreferences(savedInstanceState: Bundle?, rootKey: String?) {}
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S10 : NavHostFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S11 : ListFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        super.onViewCreated(view, savedInstanceState)
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class S12 : NotAFragment(), androidx.lifecycle.LifecycleOwner {
    override val lifecycle: Lifecycle get() = TODO()
    fun onViewCreated() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class Local {
    fun make() {
        class InFunction : BaseFragment() {
            override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
                lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
            }
        }
    }
}
