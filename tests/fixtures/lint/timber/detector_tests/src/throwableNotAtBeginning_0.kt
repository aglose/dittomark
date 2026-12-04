package t_throwableNotAtBeginning_0
import timber.log.Timber
class Example {
  fun log() {
     val e = Exception()
     Timber.d("%s", e)
  }
}
