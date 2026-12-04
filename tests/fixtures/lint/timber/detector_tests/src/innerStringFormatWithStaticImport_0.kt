package t_innerStringFormatWithStaticImport_0
import timber.log.Timber
import java.lang.String.format
class Example {
  fun log() {
     Timber.d(format("%s", "arg1"))
  }
}
