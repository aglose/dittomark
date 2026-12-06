package test.pkg

import android.os.Handler
import android.view.View
import android.view.ViewTreeObserver

fun interface MyListener {
    fun onEvent()
}

class MyAttachListener : View.OnAttachStateChangeListener {
    override fun onViewAttachedToWindow(v: View) {}
    override fun onViewDetachedFromWindow(v: View) {}
}

class CustomRegistry {
    fun addListener(l: MyListener) {}
    fun removeListener(l: MyListener) {}
    fun registerCallback(l: MyListener) {}
    fun unregisterCallback(l: MyListener) {}
    fun startTracking(l: MyListener) {}
    fun stopTracking(l: MyListener) {}
    fun removeUnpaired(l: MyListener) {}
}

class SamHolder(
    private val handler: Handler,
    private val view: View,
    private val vto: ViewTreeObserver,
    private val registry: CustomRegistry,
) {
    private fun doWork() {}

    fun testHandlerAndView() {
        handler.removeCallbacks { doWork() }

        val r = { doWork() }
        handler.post(r)
        handler.removeCallbacks(r)

        val rExplicit = Runnable { doWork() }
        handler.post(rExplicit)
        handler.removeCallbacks(rExplicit)

        handler.removeCallbacks(Runnable { doWork() })
        handler.removeCallbacks(::doWork)
        handler.removeCallbacks(this::doWork)

        view.removeCallbacks { doWork() }
        view.removeCallbacks(::doWork)
        view.removeOnAttachStateChangeListener(MyAttachListener())

        vto.removeOnGlobalLayoutListener { doWork() }
        vto.removeOnGlobalLayoutListener(::doWork)
    }

    fun testCustomRegistry() {
        registry.removeListener { doWork() }

        val l = { doWork() }
        registry.addListener(l)
        registry.removeListener(l)

        val lExplicit = MyListener { doWork() }
        registry.addListener(lExplicit)
        registry.removeListener(lExplicit)

        registry.removeListener(MyListener { doWork() })
        registry.unregisterCallback { doWork() }
        registry.stopTracking { doWork() }
        registry.removeUnpaired { doWork() }
        registry.removeListener(::doWork)
    }
}
