package test.pkg

import android.app.Activity
import android.content.Intent

class ScopeActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        intent.apply { startActivity(this) }
    }

    override fun onActivityReenter(resultCode: Int, data: Intent) {
        data.also { startActivity(it) }
    }

    fun testWithAndRun() {
        with(getIntent()) {
            startActivity(this)
        }
        getIntent().run {
            startActivity(this)
        }
        startActivity(this.intent)
        val local = getIntent()
        val copy = local.putExtra("k", 1)
        startActivity(copy)
    }
}

fun topLevelHelper(act: Activity) {
    val i = act.getIntent()
    act.startActivity(i)
}
