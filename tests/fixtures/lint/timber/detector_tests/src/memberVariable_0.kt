package t_memberVariable_0
import timber.log.Timber
class Example {
  class Bar {
    val baz = "timber"
  }
  fun log() {
    val bar = Bar()
    Timber.d(bar.baz)
  }
}
                
