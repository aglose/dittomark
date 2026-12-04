package t_exceptionLoggingUsingMethod_0
import timber.log.Timber
class Example {
  fun log(e: Exception) {
     Timber.d(e, method())
  }
  private fun method(): String {
     return "foo"
  }
}
