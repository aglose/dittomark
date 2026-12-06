package test.pkg

import android.annotation.SuppressLint
import android.os.Bundle
import android.view.LayoutInflater
import android.view.Menu
import android.view.MenuInflater
import android.view.MenuItem
import android.view.View
import android.view.ViewGroup
import androidx.activity.OnBackPressedCallback
import androidx.activity.OnBackPressedDispatcher
import androidx.compose.runtime.Composable
import androidx.core.view.MenuHost
import androidx.core.view.MenuHostHelper
import androidx.core.view.MenuProvider
import androidx.fragment.app.DialogFragment
import androidx.fragment.app.Fragment
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LiveData
import androidx.lifecycle.MutableLiveData
import androidx.lifecycle.Observer
import androidx.lifecycle.observe

open class BaseFragment : Fragment() {
    fun baseObserve(liveData: LiveData<String>) {
        liveData.observe(this, Observer { })
    }
}

class MyFragment(
    private val liveData: LiveData<String>,
    private val mutableLiveData: MutableLiveData<Int>,
    private val dispatcher: OnBackPressedDispatcher,
    private val menuHost: MenuHost,
    private val menuHostHelper: MenuHostHelper,
    private val otherFragment: Fragment,
) : BaseFragment() {

    private val cb = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {}
    }

    private val provider = object : MenuProvider {
        override fun onCreateMenu(menu: Menu, menuInflater: MenuInflater) {}
        override fun onMenuItemSelected(menuItem: MenuItem): Boolean = false
    }

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?,
    ): View? {
        // Direct LiveData.observe with Observer
        liveData.observe(this, Observer { })
        // Kotlin extension LiveDataKt.observe
        mutableLiveData.observe(this) { }
        // Safe: viewLifecycleOwner
        liveData.observe(viewLifecycleOwner, Observer { })
        mutableLiveData.observe(viewLifecycleOwner) { }
        // Helper in same class called from both onCreateView and onViewCreated (dedup check)
        sharedHelper()
        return super.onCreateView(inflater, container, savedInstanceState)
    }

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        // BackPressed
        dispatcher.addCallback(this, cb)
        // Safe: 1-arg addCallback (no LifecycleOwner)
        dispatcher.addCallback(cb)
        // Safe: viewLifecycleOwner
        dispatcher.addCallback(viewLifecycleOwner, cb)

        // MenuHost (2-arg and 3-arg)
        menuHost.addMenuProvider(provider, this)
        menuHost.addMenuProvider(provider, this, Lifecycle.State.RESUMED)
        // Named args (Kotlin functions)
        mutableLiveData.observe(owner = this) { }
        dispatcher.addCallback(owner = this, onBackPressedCallback = cb)
        // Safe: 1-arg addMenuProvider
        menuHost.addMenuProvider(provider)
        // Safe: viewLifecycleOwner
        menuHost.addMenuProvider(provider, viewLifecycleOwner)

        // MenuHostHelper
        menuHostHelper.addMenuProvider(provider, this)
        // FragmentActivity implements MenuHost
        requireActivity().addMenuProvider(provider, this)

        // Passing a different fragment instance
        liveData.observe(otherFragment, Observer { })

        // Same-class helper (indirect)
        sameClassHelper()
        // Duplicate call to sharedHelper (already reported from onCreateView)
        sharedHelper()
        // Superclass helper
        baseObserve(liveData)
        // Top-level helper taking Fragment
        topLevelObserve(this, liveData)
        // External helper class
        ExternalHelper().attachAll(this, dispatcher, menuHost, cb, provider)
        // Cross-file helper
        crossFileObserve(this, liveData)
        // Recursive cycle (must terminate)
        cycleA()
        // Anonymous object inside Fragment
        val r = object : Runnable {
            override fun run() {
                liveData.observe(this@MyFragment, Observer { })
            }
        }
        r.run()
        // Composable helper should not be recursed into
        composableHelper()
        // setContent should not be recursed into
        setContent {
            liveData.observe(this, Observer { })
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onActivityCreated(savedInstanceState: Bundle?) {
        super.onActivityCreated(savedInstanceState)
        liveData.observe(this, Observer { })
    }

    override fun onViewStateRestored(savedInstanceState: Bundle?) {
        super.onViewStateRestored(savedInstanceState)
        dispatcher.addCallback(this, cb)
    }

    // Non-lifecycle method: safe
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        liveData.observe(this, Observer { })
        dispatcher.addCallback(this, cb)
        menuHost.addMenuProvider(provider, this)
    }

    override fun onStart() {
        super.onStart()
        liveData.observe(this, Observer { })
    }

    private fun sameClassHelper() {
        liveData.observe(this, Observer { })
    }

    private fun sharedHelper() {
        mutableLiveData.observe(this, Observer { })
    }

    private fun cycleA() {
        cycleB()
    }

    private fun cycleB() {
        liveData.observe(this, Observer { })
        cycleA()
    }

    @Composable
    private fun composableHelper() {
        liveData.observe(this, Observer { })
    }

    private fun setContent(content: () -> Unit) {
        content()
    }

    @Suppress("FragmentLiveDataObserve")
    private fun suppressedHelper() {
        liveData.observe(this, Observer { })
    }
}

class SuppressedFragment(
    private val liveData: LiveData<String>,
    private val dispatcher: OnBackPressedDispatcher,
    private val menuHost: MenuHost,
    private val cb: OnBackPressedCallback,
    private val provider: MenuProvider,
) : Fragment() {
    @Suppress("FragmentLiveDataObserve")
    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?,
    ): View? {
        liveData.observe(this, Observer { })
        return null
    }

    @SuppressLint("FragmentBackPressedCallback", "FragmentAddMenuProvider")
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        dispatcher.addCallback(this, cb)
        menuHost.addMenuProvider(provider, this)
    }
}

class MyDialogFragment(
    private val liveData: LiveData<String>,
    private val dispatcher: OnBackPressedDispatcher,
    private val menuHost: MenuHost,
    private val cb: OnBackPressedCallback,
    private val provider: MenuProvider,
) : DialogFragment() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        // DialogFragment is excluded!
        liveData.observe(this, Observer { })
        dispatcher.addCallback(this, cb)
        menuHost.addMenuProvider(provider, this)
    }
}

open class CustomDialogBase : DialogFragment()
class SubDialogFragment(private val liveData: LiveData<String>) : CustomDialogBase() {
    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        liveData.observe(this, Observer { })
    }
}

class MenuProviderFragment(private val menuHost: MenuHost) : Fragment(), MenuProvider {
    override fun onCreateMenu(menu: Menu, menuInflater: MenuInflater) {}
    override fun onMenuItemSelected(menuItem: MenuItem): Boolean = false

    override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        // `this` is passed as MenuProvider (not LifecycleOwner) — safe!
        menuHost.addMenuProvider(this, viewLifecycleOwner)
        // `this` is passed as both MenuProvider and LifecycleOwner — unsafe on 2nd arg!
        menuHost.addMenuProvider(this, this)
    }
}

class NotAFragment(
    private val liveData: LiveData<String>,
    private val lifecycle: Lifecycle,
) : LifecycleOwner {
    override val lifecycle: Lifecycle get() = this.lifecycle
    fun onViewCreated(view: View, savedInstanceState: Bundle?) {
        liveData.observe(this, Observer { })
    }
}

fun topLevelObserve(fragment: Fragment, liveData: LiveData<String>) {
    liveData.observe(fragment, Observer { })
}

class ExternalHelper {
    fun attachAll(
        fragment: Fragment,
        dispatcher: OnBackPressedDispatcher,
        menuHost: MenuHost,
        cb: OnBackPressedCallback,
        provider: MenuProvider,
    ) {
        dispatcher.addCallback(fragment, cb)
        menuHost.addMenuProvider(provider, fragment)
    }
}

fun anonFragment(liveData: LiveData<String>): Fragment {
    return object : Fragment() {
        override fun onViewCreated(view: View, savedInstanceState: Bundle?) {
            liveData.observe(this, Observer { })
        }
    }
}
