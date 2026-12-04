package foo

import android.app.Activity
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import com.google.android.material.bottomsheet.BottomSheetDialogFragment
import foo.base.Act
import foo.base.BaseActivity
import foo.base.BaseDialog
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

class A1 : BaseActivity() {
    override fun onStart() {
        super.onStart()
        GlobalScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class A2 : Act() {
    override fun onResume() {
        super.onResume()
        GlobalScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

// DialogFragments are Fragments here.
class D1 : BaseDialog() {
    override fun onStart() {
        super.onStart()
        GlobalScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

class D2 : BottomSheetDialogFragment() {
    override fun onStart() {
        super.onStart()
        GlobalScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

// A platform Activity is not androidx.core's ComponentActivity.
class P1 : Activity(), LifecycleOwner {
    override val lifecycle: Lifecycle get() = TODO()
    override fun onStart() {
        super.onStart()
        GlobalScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}
