package t_innerStringFormatInNestedMethods_0
import timber.log.Timber
class Example {
  fun log() {
     Timber.d(id(String.format("%s", "arg1")))
  }
  private fun id(s: String): String { return s }
}
