package test.pkg

import android.app.Activity
import android.os.Bundle

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        title = getString(R.string.used_in_code) + getString(R.string.dotted_used)
    }
}
