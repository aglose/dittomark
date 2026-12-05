package test.pkg

import android.annotation.TargetApi
import android.app.NotificationManager
import android.os.Build
import android.view.View
import androidx.annotation.RequiresApi

fun testInlinedApi(): Int {
    val a = NotificationManager.IMPORTANCE_HIGH
    val b = View.IMPORTANT_FOR_AUTOFILL_NO
    val ok1 = View.VISIBLE
    val ok2 = Build.VERSION_CODES.O

    val ok3 = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
        NotificationManager.IMPORTANCE_HIGH
    } else {
        0
    }
    return a + b + ok1 + ok2 + ok3
}

@RequiresApi(Build.VERSION_CODES.O)
fun guardedByRequiresApi(): Int = View.IMPORTANT_FOR_AUTOFILL_NO

@TargetApi(26)
fun guardedByTargetApi(): Int = View.IMPORTANT_FOR_AUTOFILL_NO
