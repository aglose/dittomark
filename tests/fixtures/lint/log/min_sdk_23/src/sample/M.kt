package sample

import android.util.Log

private const val TAG = "MyVeryLongTagNameThatIsTooLong"

fun f() {
    Log.d(TAG, "m")
    Log.isLoggable("IsLoggableTagThatIsWayTooLong", Log.DEBUG)
}
