package test.pkg

import android.app.Activity
import android.app.AlertDialog
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

class A(val inflater: LayoutInflater) {
    val field = inflater.inflate(R.layout.params, null)
    val getter: View get() = inflater.inflate(R.layout.params, null)

    fun f(parent: ViewGroup) {
        inflater.inflate(R.layout.params, null)
        inflater.inflate(R.layout.app_params, null, false)
        inflater.inflate(R.layout.plain_params, null)
        inflater.inflate(R.layout.child_params, null)
        inflater.inflate(R.layout.land_params, null)
        inflater.inflate(R.layout.missing, null)
        inflater.inflate(R.layout.params, parent)
        inflater.inflate(R.layout.params, parent, false)
        inflater.inflate(R.id.params, null)
        inflater.inflate(android.R.layout.simple_list_item_1, null)
        inflater.inflate(test.pkg.R.layout.params, null)
        inflater?.inflate(R.layout.params, null)
        inflater.inflate(R.layout.params, (null))
        LayoutInflater.from(parent.context).inflate(R.layout.params, null)
        val v = inflater.inflate(R.layout.params, null)
        parent.addView(v)
    }

    fun dialog(a: Activity) {
        val view = inflater.inflate(R.layout.params, null)
        AlertDialog.Builder(a).setView(view).show()
    }

    fun dialog2(a: Activity) {
        val view = inflater.inflate(R.layout.params, null)
        val b = AlertDialog.Builder(a)
        b.setView(view)
    }

    fun notDialog(a: Activity, g: ViewGroup) {
        val view = inflater.inflate(R.layout.params, null)
        g.addView(view)
    }

    @Suppress("InflateParams")
    fun suppressed() {
        inflater.inflate(R.layout.params, null)
    }
}
