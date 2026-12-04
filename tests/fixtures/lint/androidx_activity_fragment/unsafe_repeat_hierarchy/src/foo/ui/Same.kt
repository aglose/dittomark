package foo.ui

import android.os.Bundle
import android.view.View
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.launch

// A class of this package, declared in another file.
class S13 : SamePackageBase() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}
