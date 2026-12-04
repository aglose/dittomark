package test.pkg

import android.R
import android.app.Activity
import android.view.View

class Framework : Activity() {
    fun f() {
        setContentView(R.layout.simple_list_item_1)
        findViewById<View>(R.id.text1)
    }
}
