package test.pkg

import android.media.session.MediaSession
import android.os.Bundle

class BadCallback : MediaSession.Callback() {
    override fun onPlay() {}
}

class GoodCallback : MediaSession.Callback() {
    override fun onPlayFromSearch(query: String?, extras: Bundle?) {}
}

abstract class AbstractCallback : MediaSession.Callback()
