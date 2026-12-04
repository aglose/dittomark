package t_exceptionLoggingUsingParameter_0
import timber.log.Timber
class Example {
  fun log(e: Exception, message: String) {
     Timber.d(e, message)
  }
}
