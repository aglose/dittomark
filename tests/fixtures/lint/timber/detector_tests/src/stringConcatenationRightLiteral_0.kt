package t_stringConcatenationRightLiteral_0
import timber.log.Timber
class Example {
  fun log() {
     val bar = "bar"
     Timber.d("foo${"$"}bar")
  }
}
