package t_exceptionLoggingUsingExceptionMessage_0
import timber.log.Timber
class Example {
  fun log() {
     val e = Exception()
     Timber.d(e.message)
  }
}
