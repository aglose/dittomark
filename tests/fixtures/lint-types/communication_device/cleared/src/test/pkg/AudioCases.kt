package test.pkg

import android.media.AudioDeviceInfo
import android.media.AudioManager

fun useAudio(am: AudioManager, dev: AudioDeviceInfo) {
    am.setCommunicationDevice(dev)
    am.clearCommunicationDevice()
}
