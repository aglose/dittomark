package t_wrongArgTypesInTag_0
import timber.log.Timber
class Example {
  fun log() {
     Timber.tag("tag").d("%d", "arg1")
  }
}
