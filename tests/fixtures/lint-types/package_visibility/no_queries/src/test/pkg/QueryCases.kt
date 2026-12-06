package test.pkg

import android.content.Intent
import android.content.pm.PackageManager

fun queryApis(pm: PackageManager, intent: Intent) {
    pm.getInstalledPackages(0)
    pm.getInstalledApplications(0)
    pm.queryIntentActivities(intent, 0)
    pm.queryIntentServices(intent, 0)
    pm.queryBroadcastReceivers(intent, 0)
    pm.queryContentProviders(null, 0, 0)
    intent.resolveActivity(pm)
    intent.resolveActivityInfo(pm, 0)
    pm.resolveActivity(intent, 0)
}
