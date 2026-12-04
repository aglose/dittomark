package test.pkg

import android.app.Activity
import android.os.Bundle

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        resources.getStringArray(R.array.arr_used)
        resources.obtainTypedArray(R.array.typed)
        resources.getQuantityString(R.plurals.plural_used, 1)
        obtainStyledAttributes(R.styleable.MyView)
    }
}
