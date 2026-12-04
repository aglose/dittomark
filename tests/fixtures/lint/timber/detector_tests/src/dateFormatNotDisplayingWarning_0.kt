package t_dateFormatNotDisplayingWarning_0
import timber.log.Timber
class Example {
  fun log() {
    Timber.d("%tc", java.util.Date())
  }
}
