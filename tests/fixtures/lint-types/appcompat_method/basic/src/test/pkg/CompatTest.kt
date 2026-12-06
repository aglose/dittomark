package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.os.Bundle
import android.view.ActionMode
import android.view.Menu
import android.view.MenuItem
import android.view.Window
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.view.ActionMode as SupportActionMode

open class BaseCompatActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // All 6 flagged methods:
        getActionBar()
        startActionMode(dummyCallback())
        setProgressBarVisibility(true)
        setProgressBarIndeterminateVisibility(true)
        setProgressBarIndeterminate(true)
        requestWindowFeature(Window.FEATURE_NO_TITLE)

        // Qualified / super calls:
        this.getActionBar()
        super.getActionBar()

        // Kotlin property syntax for getActionBar():
        val ab = actionBar
        ab?.hide()

        // Good support equivalents (must not report):
        getSupportActionBar()
        supportActionBar?.hide()
        startSupportActionMode(dummySupportCallback())
        setSupportProgressBarVisibility(true)
        setSupportProgressBarIndeterminateVisibility(true)
        setSupportProgressBarIndeterminate(true)
        supportRequestWindowFeature(Window.FEATURE_NO_TITLE)

        // Suppressed:
        @Suppress("AppCompatMethod")
        getActionBar()
    }

    @SuppressLint("AppCompatMethod")
    fun suppressedMethod() {
        requestWindowFeature(Window.FEATURE_NO_TITLE)
    }

    fun callOnOtherActivity(other: Activity) {
        other.getActionBar()
    }

    fun innerAndAnonymous() {
        val r = object : Runnable {
            override fun run() {
                getActionBar()
            }
        }
        r.run()
    }

    inner class NestedHelper {
        fun helper() {
            getActionBar()
        }
    }

    // Custom overload not on Activity (must not report):
    fun getActionBar(dummy: Int): Int = dummy
    fun callCustomOverload() {
        getActionBar(42)
    }

    private fun dummyCallback(): ActionMode.Callback = object : ActionMode.Callback {
        override fun onCreateActionMode(mode: ActionMode, menu: Menu) = false
        override fun onPrepareActionMode(mode: ActionMode, menu: Menu) = false
        override fun onActionItemClicked(mode: ActionMode, item: MenuItem) = false
        override fun onDestroyActionMode(mode: ActionMode) {}
    }

    private fun dummySupportCallback(): SupportActionMode.Callback = object : SupportActionMode.Callback {
        override fun onCreateActionMode(mode: SupportActionMode, menu: Menu) = false
        override fun onPrepareActionMode(mode: SupportActionMode, menu: Menu) = false
        override fun onActionItemClicked(mode: SupportActionMode, item: MenuItem) = false
        override fun onDestroyActionMode(mode: SupportActionMode) {}
    }
}

class ChildCompatActivity : BaseCompatActivity() {
    fun testInherited() {
        getActionBar()
        requestWindowFeature(Window.FEATURE_NO_TITLE)
    }
}

class PlainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        getActionBar()
        requestWindowFeature(Window.FEATURE_NO_TITLE)
    }
}

class NonActivity {
    fun getActionBar(): String = "ok"
    fun test() {
        getActionBar()
    }
}
