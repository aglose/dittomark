package app.pkg

import android.annotation.TargetApi
import android.os.Build

@TargetApi(21)
class A {
    @TargetApi(value = 22)
    fun f() {}

    @TargetApi(Build.VERSION_CODES.M)
    val p: Int = 0

    @get:TargetApi(23)
    val q: Int = 0

    @TargetApi(24) constructor()

    fun g(@TargetApi(21) x: Int) {
        @TargetApi(21) val local = 1
        @TargetApi(21)
        fun localFun() {}
    }

    @TargetApi(21)
    object O

    @android.annotation.TargetApi(25)
    fun h() {}

    @TargetApi(21) companion object
}

@TargetApi(26)
fun top() {}

@TargetApi(27)
val topProp = 1

class B @TargetApi(28) constructor(@TargetApi(29) val z: Int)

@TargetApi(21) interface I
@TargetApi(21) enum class E { @TargetApi(21) X }
@TargetApi
fun noArg() {}
@TargetApi( 21 )
fun spaced() {}
