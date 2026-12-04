package t_stringConcatenationLeftLiteral_0
import timber.log.Timber
class Example {
  fun log() {
     val foo = "foo"
     Timber.d("${"$"}{foo}bar")
  }
}
