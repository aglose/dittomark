package t_stringConcatenationInsideTernary_0
import timber.log.Timber
class Example {
  fun log() {
     val s = "world!"
     Timber.d(if(true) "Hello, ${"$"}s" else "Bye")
  }
}
