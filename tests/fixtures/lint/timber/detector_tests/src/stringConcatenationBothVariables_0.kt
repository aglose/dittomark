package t_stringConcatenationBothVariables_0
import timber.log.Timber
class Example {
  fun log() {
     val foo = "foo"
     val bar = "bar"
     Timber.d("${"$"}foo${"$"}bar")
  }
}
