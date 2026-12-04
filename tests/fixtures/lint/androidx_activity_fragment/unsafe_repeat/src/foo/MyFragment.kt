package foo

import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

// The detector's own tests.
class MyFragment : Fragment() {
    fun onCreateView() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class WithLifecycle : Fragment() {
    fun onCreateView() {
        GlobalScope.launch {
            lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class WithViewLifecycleOwner : Fragment() {
    fun onCreateView() {
        GlobalScope.launch {
            viewLifecycleOwner.repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class WithGetter : Fragment() {
    fun onCreateView() {
        GlobalScope.launch {
            getViewLifecycleOwner().lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class BaseFragment : Fragment()
interface FragmentListener
interface OtherFragmentListener

class Extended : BaseFragment(), FragmentListener {
    fun onCreateView() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class TwoListeners : FragmentListener, OtherFragmentListener, BaseFragment() {
    fun onCreateView() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class Dialog : DialogFragment() {
    fun onCreateView() {
        GlobalScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) { }
        }
    }
}

class WithOutsideLaunch : Fragment() {
    fun onCreateView() {
        with(viewLifecycleOwner) {
            lifecycleScope.launch {
                repeatOnLifecycle(Lifecycle.State.STARTED) {}
            }
        }
    }
}

class ScopeDirectly : Fragment() {
    fun onCreateView() {
        viewLifecycleOwner.lifecycleScope.launch {
            viewLifecycleOwner.repeatOnLifecycle(Lifecycle.State.STARTED) {}
        }
    }
}

// The lifecycle functions, and the others.
class Lifecycles : Fragment() {
    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View? {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        return null
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    @Deprecated("")
    override fun onActivityCreated(savedInstanceState: Bundle?) {
        super.onActivityCreated(savedInstanceState)
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    override fun onViewStateRestored(savedInstanceState: Bundle?) {
        super.onViewStateRestored(savedInstanceState)
        lifecycleScope.launch { lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    override fun onStart() {
        super.onStart()
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }

    fun helper() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

// The enclosing call: its receiver, and the whole body's text.
class Scopes : Fragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        val unused = "VIEWLIFECYCLEOWNER"
    }

    override fun onCreateView(inflater: LayoutInflater, container: ViewGroup?, savedInstanceState: Bundle?): View? {
        viewLifecycleOwner.lifecycleScope.launch {
            launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        }
        return null
    }

    override fun onViewStateRestored(savedInstanceState: Bundle?) {
        super.onViewStateRestored(savedInstanceState)
        lifecycleScope.launch {
            run { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        }
    }
}

// Inside an object literal: its own class and methods.
class Outer : Fragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        val inner = object : Fragment() {
            override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
                lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
            }
        }
        val other = object : Runnable {
            override fun run() {
                lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
            }
        }
        lifecycleScope.launch {
            fun local() {
                lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
            }
        }
    }
}

val topLevel = object : Fragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
    }
}

// Kotlin's `contains(..., ignoreCase = true)`: a dotted or dotless i matches `i`.
class Cases : Fragment() {
    fun onViewCreated() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        val s = "vİewLifecycleOwner"
    }

    fun onCreateView() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        val s = "vıewLifecycleOwner"
    }

    fun onActivityCreated() {
        lifecycleScope.launch { repeatOnLifecycle(Lifecycle.State.STARTED) { } }
        val s = "vjewLifecycleOwner"
    }
}
