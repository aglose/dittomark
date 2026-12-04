package test.pkg

import android.app.Activity
import android.os.Bundle
import test.pkg.R.string.g_import_used
import test.pkg.R.string.g_import_unused
import test.pkg.R.string
import test.pkg.R as AppR

class MainActivity : Activity() {
    val a = g_import_used + string.g_nested + AppR.string.g_alias_r + test.pkg.R.string.g_plain
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(AppR.layout.activity_main)
    }
}
