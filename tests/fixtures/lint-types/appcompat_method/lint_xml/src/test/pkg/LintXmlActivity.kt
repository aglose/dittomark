package test.pkg

import android.app.Activity
import androidx.appcompat.app.AppCompatActivity

class FakeBarHolder {
    val actionBar: String = "fake"
}

class LintXmlActivity : AppCompatActivity() {
    fun testQualifiedProps(other: Activity?, holder: FakeBarHolder) {
        val a = this.actionBar
        val b = other?.actionBar
        val c = other?.getActionBar()
        val ok1 = holder.actionBar
        val actionBar = "localShadow"
        val ok2 = actionBar
        if (a != null && b != null && c != null && ok1 == ok2) return
    }
}
