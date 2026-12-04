package t_exceptionLoggingUsingFinalField_0
import timber.log.Timber
class Example {
  private val message = ""
  fun log() {
     val e = Exception()
     Timber.d(e, message)
  }
}
