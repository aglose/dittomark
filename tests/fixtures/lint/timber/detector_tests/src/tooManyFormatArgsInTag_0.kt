package t_tooManyFormatArgsInTag_0
import timber.log.Timber
class Example {
  fun log() {
     Timber.tag("tag").d("%s %s", "arg1")
  }
}
