package test

import android.annotation.SuppressLint
import android.app.Notification
import android.content.pm.ServiceInfo
import android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE
import androidx.work.ForegroundInfo

const val SYNC_TYPE = ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC

fun positiveCases(n: Notification) {
    // Missing dataSync
    ForegroundInfo(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
    // location is in manifest, only dataSync missing
    ForegroundInfo(2, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC or ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION)
    // Multiple missing types
    ForegroundInfo(
        3,
        n,
        ServiceInfo.FOREGROUND_SERVICE_TYPE_PHONE_CALL or
            FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE or
            ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
    )
    // Via const val & literal
    ForegroundInfo(4, n, SYNC_TYPE)
    ForegroundInfo(5, n, 1)
}

fun negativeCases(n: Notification, dynamicType: Int) {
    // 2-arg ctor
    ForegroundInfo(1, n)
    // Declared in manifest
    ForegroundInfo(2, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION)
    ForegroundInfo(3, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION or ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    // Not in SERVICE_TYPE_MAPPING or <= 0
    ForegroundInfo(4, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_NONE)
    ForegroundInfo(5, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MANIFEST)
    ForegroundInfo(6, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA)
    // Non-constant
    ForegroundInfo(7, n, dynamicType)
}

@SuppressLint("SpecifyForegroundServiceType")
fun suppressed(n: Notification) {
    ForegroundInfo(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
}
