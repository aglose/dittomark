package test.pkg

import android.content.Intent
import android.content.pm.PackageManager

fun queryApis(pm: PackageManager, intent: Intent) {
    pm.getInstalledPackages(0)
    pm.getInstalledApplications(0)
    pm.queryIntentActivities(intent, 0)
    intent.resolveActivity(pm)
}
