package t_usingFullyQualifiedAndroidLogWithThreeArguments_0
class Example {
  fun log() {
    android.util.Log.d("TAG", "msg", Exception())
  }
}
