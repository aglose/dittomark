package test.pkg

import android.app.Activity
import android.view.View
import android.widget.FrameLayout
import androidx.recyclerview.widget.RecyclerView

class B : Activity() {
    private val lazyRv by lazy { findViewById<RecyclerView>(R.id.wrapped) }
    fun a(rv: RecyclerView) {
        rv.setHasFixedSize(true)
    }
}

class C : Activity() {
    init {
        findViewById<View>(R.id.wrapped)
    }
    fun a(rv: RecyclerView) {
        rv.setHasFixedSize(true)
    }
}

class D : Activity() {
    fun a(rv: RecyclerView, v: View? = findViewById(R.id.wrapped)) {
        rv.setHasFixedSize(true)
    }
}

class E : Activity() {
    fun a(rv: RecyclerView, holder: FrameLayout) {
        rv.setHasFixedSize(true)
        holder.foreground = findViewById<View>(R.id.wrapped).background
    }
}

class F : Activity() {
    val x: View = findViewById(R.id.wrapped)
    val y: View get() = findViewById(R.id.wrapped)
    fun a(rv: RecyclerView) {
        rv.setHasFixedSize(true)
    }
}

class G(val rv: RecyclerView) : Activity() {
    constructor(r: RecyclerView, z: Int) : this(r) {
        findViewById<View>(R.id.wrapped)
    }
    fun a() {
        rv?.setHasFixedSize(true)
        val f = { findViewById<View>(R.id.wrapped) }
        fun local() = findViewById<View>(android.R.id.wrapped)
    }
}
