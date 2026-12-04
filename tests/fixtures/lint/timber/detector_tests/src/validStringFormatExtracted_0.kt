package t_validStringFormatExtracted_0
import timber.log.Timber
class Example {
  fun log() {
    val message = String.format("%s", "foo")
    Timber.d(message)
  }
}
