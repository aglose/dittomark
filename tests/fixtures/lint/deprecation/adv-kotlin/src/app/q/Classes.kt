package app.q

import android.service.chooser.ChooserTargetService
import android.service.chooser.ChooserTargetService as Cts
import androidx.wear.watchface.`WatchFaceService`

abstract class ViaAlias : Cts()

class Holder {
    abstract class Inner : ChooserTargetService()
    companion object : WatchFaceService()
}

class Holder2 {
    companion object Named : WatchFaceService()
}

abstract class `Spaced Chooser` : ChooserTargetService()

abstract class Ticked : WatchFaceService()

fun f() = object : ChooserTargetService() {
    override fun onGetChooserTargets(a: android.content.ComponentName?, b: android.content.IntentFilter?) = null
}

abstract class Both : ChooserTargetService()

typealias W = android.support.wearable.watchface.WatchFaceService
abstract class ViaTypeAlias : W()
