package t_exceptionLoggingUsingNonFinalField_0
import timber.log.Timber
class Example {
  private var message = ""
  fun log() {
     val e = Exception()
     Timber.d(e, message)
  }
}
