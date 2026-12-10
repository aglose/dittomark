package test.pkg

import android.os.Parcelable
import kotlinx.parcelize.Parcelize

@Parcelize
data class CallData(
    val sessionId: SessionId,
    val roomId: RoomId,
    val isAudioCall: Boolean,
) : NodeInputs,
    Parcelable

class Short(
    val a: Int,
) : Base(),
    Other

class WithBody(
    val sessionId: SessionId,
    val roomId: RoomId,
) : NodeInputs,
    Parcelable {
    fun f() = 1
}

fun shortFunction(
    a: Int,
    b: Int,
): Int = a + b
