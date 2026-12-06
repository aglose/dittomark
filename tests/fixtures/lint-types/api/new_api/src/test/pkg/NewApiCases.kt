package test.pkg

import android.annotation.TargetApi
import android.app.NotificationChannel
import android.os.Build
import android.os.LocaleList
import android.view.View
import androidx.annotation.RequiresApi

class FakeView {
    fun setTooltipText(s: CharSequence?) {}
}

fun testNewApi(view: View, fake: FakeView) {
    // Unguarded API 26 / 24 calls -> NewApi
    view.setTooltipText("hi")
    LocaleList.getDefault()
    NotificationChannel("id", "name", 3)

    // API 21 -> OK
    view.setElevation(4f)

    // Non-SDK -> OK
    fake.setTooltipText("hi")

    // Guarded by SDK_INT
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        view.setTooltipText("guarded")
        NotificationChannel("id", "name", 3)
    }

    // Early return guard
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.N) {
        return
    }
    LocaleList.getDefault()
}

@RequiresApi(Build.VERSION_CODES.O)
fun guardedReq(view: View) {
    view.setTooltipText("ok")
}

@TargetApi(26)
fun guardedTarget(view: View) {
    view.setTooltipText("ok")
}
