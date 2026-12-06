package test.pkg

import android.annotation.SuppressLint
import android.view.View
import androidx.annotation.IntDef

const val TOP_A = 10
const val TOP_B = 20

@Retention(AnnotationRetention.SOURCE)
@IntDef(TOP_A, TOP_B)
annotation class TopMode

object Modes {
    const val MODE_A = 0
    const val MODE_B = 1
    const val MODE_C = 2
    const val OTHER = 99
    const val ALIAS_A = MODE_A
}

@Retention(AnnotationRetention.SOURCE)
@IntDef(Modes.MODE_A, Modes.MODE_B, Modes.MODE_C)
annotation class Mode

@Retention(AnnotationRetention.SOURCE)
@IntDef(value = [Modes.MODE_A, Modes.MODE_B], open = true)
annotation class OpenMode

@Retention(AnnotationRetention.SOURCE)
@IntDef(value = [FLAG_1, FLAG_2], flag = true)
annotation class MyFlags

const val FLAG_1 = 1 shl 0
const val FLAG_2 = 1 shl 1

class SwitchHost {
    companion object {
        const val LOCAL_X = 1
        const val LOCAL_Y = 2
    }

    @Retention(AnnotationRetention.SOURCE)
    @IntDef(LOCAL_X, LOCAL_Y)
    annotation class LocalMode

    fun missingSameClass(@LocalMode m: Int) {
        when (m) {
            LOCAL_X -> println("x")
        }
    }

    fun missingOtherClass(@Mode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
        }
    }

    fun complete(@Mode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
            Modes.MODE_B -> println("b")
            Modes.MODE_C -> println("c")
        }
    }

    fun withElse(@Mode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
            else -> println("other")
        }
    }

    fun withLiteral(@Mode m: Int) {
        when (m) {
            0 -> println("zero")
            Modes.MODE_B -> println("b")
        }
    }

    fun withUnexpectedConst(@Mode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
            Modes.OTHER -> println("wrong")
        }
    }

    fun withAlias(@Mode m: Int) {
        when (m) {
            Modes.ALIAS_A -> println("a")
            Modes.MODE_B -> println("b")
            Modes.MODE_C -> println("c")
        }
    }

    fun withOpenMode(@OpenMode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
        }
    }

    fun withFlags(@MyFlags f: Int) {
        when (f) {
            FLAG_1 -> println("1")
        }
    }

    fun withTopLevel(@TopMode t: Int) {
        when (t) {
            TOP_A -> println("a")
        }
    }

    @Mode
    fun getMode(): Int = Modes.MODE_A

    fun switchOnCall() {
        when (getMode()) {
            Modes.MODE_A -> println("a")
        }
    }

    fun switchOnLocal() {
        val m = getMode()
        when (m) {
            Modes.MODE_B -> println("b")
        }
    }

    fun switchOnViewVisibility(view: View) {
        when (view.visibility) {
            View.VISIBLE -> println("vis")
        }
        when (view.getVisibility()) {
            View.VISIBLE, View.GONE -> println("vg")
        }
        val vis = view.visibility
        when (vis) {
            View.INVISIBLE -> println("inv")
        }
    }

    fun switchOnNullable(@Mode m: Int?) {
        when (m) {
            Modes.MODE_A -> println("a")
        }
    }

    fun switchOnIf(cond: Boolean, @Mode a: Int, b: Int) {
        when (if (cond) a else b) {
            Modes.MODE_A -> println("a")
        }
    }

    fun switchOnParen(@Mode m: Int) {
        when ((m)) {
            Modes.MODE_A -> println("a")
        }
    }

    fun switchWithoutSubject(@Mode m: Int) {
        when {
            m == Modes.MODE_A -> println("a")
        }
    }

    @SuppressLint("SwitchIntDef")
    fun suppressed(@Mode m: Int) {
        when (m) {
            Modes.MODE_A -> println("a")
        }
    }
}

fun topLevelSwitch(@TopMode t: Int) {
    when (t) {
        TOP_A -> println("a")
    }
}
