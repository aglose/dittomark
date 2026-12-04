package t_systemTimeMillisValidMessage_0
import timber.log.Timber
class Example {
  fun log() {
    Timber.d("%tc", System.currentTimeMillis())
  }
}
