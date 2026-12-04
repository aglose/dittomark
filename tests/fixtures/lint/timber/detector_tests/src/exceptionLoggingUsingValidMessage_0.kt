package t_exceptionLoggingUsingValidMessage_0
import timber.log.Timber
class Example {
  fun log() {
     val e = Exception()
     Timber.d(e, "Valid message")
  }
}
