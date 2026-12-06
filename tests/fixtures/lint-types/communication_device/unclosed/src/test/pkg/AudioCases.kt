package test.pkg

import android.annotation.SuppressLint
import android.media.AudioDeviceInfo
import android.media.AudioManager

class FakeAudio {
    fun setCommunicationDevice(d: AudioDeviceInfo) {}
}

fun useAudio(am: AudioManager, fake: FakeAudio, dev: AudioDeviceInfo) {
    fake.setCommunicationDevice(dev)
    am.setCommunicationDevice(dev)
}

@SuppressLint("SetAndClearCommunicationDevice")
fun suppressedAudio(am: AudioManager, dev: AudioDeviceInfo) {
    am.setCommunicationDevice(dev)
}
