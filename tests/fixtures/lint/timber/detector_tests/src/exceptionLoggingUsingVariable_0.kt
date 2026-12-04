package t_exceptionLoggingUsingVariable_0
import timber.log.Timber
class Example {
  fun log() {
     val msg = "Hello"
     val e = Exception()
     Timber.d(e, msg)  
  }
}
