package com.example.lifecycle

import android.annotation.SuppressLint
import android.view.View
import android.widget.TextView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.whenCreated
import androidx.lifecycle.whenResumed
import androidx.lifecycle.whenStarted
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

suspend fun doSuspend() {}
fun doNormal() {}

class CustomView(val v: View) : View(v.context) {
    fun customAction() {}
}

fun touchView(v: View) {
    v.visibility = View.GONE
    v.invalidate()
}

fun deepLevel1(v: View) { deepLevel2(v) }
fun deepLevel2(v: View) { deepLevel3(v) }
fun deepLevel3(v: View) { deepLevel4(v) }
fun deepLevel4(v: View) { v.invalidate() }

suspend fun suspendHelperWithTry(v: View) {
    try {
        doSuspend()
    } finally {
        v.invalidate()
    }
}

suspend fun suspendCallingSuspend() {
    doSuspend()
}

suspend fun testCases(
    lifecycle: Lifecycle,
    owner: LifecycleOwner,
    view: View,
    textView: TextView,
    customView: CustomView,
    scope: CoroutineScope
) {
    // 1. Basic whenStarted + suspend in try + View call in finally
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            view.invalidate()
            textView.setText("done")
            customView.customAction()
        }
    }

    // 2. whenCreated and whenResumed via LifecycleOwner
    owner.whenCreated {
        try {
            doSuspend()
        } finally {
            view.invalidate()
        }
    }
    owner.whenResumed {
        try {
            doSuspend()
        } finally {
            view.invalidate()
        }
    }

    // 3. Indirect View access via helper function (depth 1, 2, 3, 4)
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            touchView(view)
            deepLevel1(view)
            deepLevel2(view)
        }
    }

    // 4. Negative: no suspend call in try block
    lifecycle.whenStarted {
        try {
            doNormal()
        } finally {
            view.invalidate()
        }
    }

    // 5. Catch block vs finally block
    lifecycle.whenStarted {
        try {
            doSuspend()
        } catch (e: Exception) {
            view.invalidate()
        }
    }

    // 6. Nested try: outer has suspend, inner does not
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            try {
                doNormal()
            } finally {
                view.invalidate()
            }
        }
    }

    // 7. Nested try inside try: inner has suspend, outer finally should know!
    lifecycle.whenStarted {
        try {
            try {
                doSuspend()
            } finally {
                doNormal()
            }
        } finally {
            view.invalidate()
        }
    }

    // 8. Suspend helper containing try-finally
    lifecycle.whenStarted {
        suspendHelperWithTry(view)
    }

    // 9. Suspend inside non-suspend lambda (e.g. run) vs suspend lambda (launch)
    lifecycle.whenStarted {
        try {
            scope.launch {
                doSuspend()
            }
        } finally {
            view.invalidate()
        }
    }
    lifecycle.whenStarted {
        try {
            run {
                doSuspend()
            }
        } finally {
            view.invalidate()
        }
    }

    // 10. Guarded by isAtLeast in if / when
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            if (lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)) {
                view.invalidate()
            } else {
                view.requestLayout()
            }
            when {
                lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED) -> view.invalidate()
                else -> view.requestLayout()
            }
        }
    }

    // 11. Local declaration / lambda / class in finally
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            val h = view.getHeight()
            listOf(1).forEach {
                view.invalidate()
            }
        }
    }

    // 12. View call as argument to non-view function
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            println(view.getHeight())
        }
    }

    // 13. Suppressed
    @SuppressLint("UnsafeLifecycleWhenUsage")
    lifecycle.whenStarted {
        try {
            doSuspend()
        } finally {
            view.invalidate()
        }
    }
}
