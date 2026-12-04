package t_tooManyArgsInTag_0
import timber.log.Timber
class Example {
  fun log() {
     Timber.tag("tag").d("%s", "arg1", "arg2")
  }
}
