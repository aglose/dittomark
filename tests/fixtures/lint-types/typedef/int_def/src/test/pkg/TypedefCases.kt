package test.pkg

import android.content.Context
import android.view.View
import android.widget.Toast
import androidx.annotation.IntDef
import androidx.annotation.LongDef
import androidx.annotation.StringDef

const val MODE_A = 1
const val MODE_B = 2
const val MODE_OTHER = 99

@IntDef(MODE_A, MODE_B)
@Retention(AnnotationRetention.SOURCE)
annotation class Mode

const val FLAG_1 = 1
const val FLAG_2 = 2
const val FLAG_4 = 4
const val FLAG_BAD = 8

@IntDef(flag = true, value = [FLAG_1, FLAG_2, FLAG_4])
@Retention(AnnotationRetention.SOURCE)
annotation class Flags

const val LONG_A = 1L
const val LONG_B = 2L

@LongDef(LONG_A, LONG_B)
@Retention(AnnotationRetention.SOURCE)
annotation class LongMode

const val STR_A = "a"
const val STR_B = "b"

@StringDef(STR_A, STR_B)
@Retention(AnnotationRetention.SOURCE)
annotation class StrMode

fun takeMode(@Mode m: Int) {}
fun takeFlags(@Flags f: Int) {}
fun takeLong(@LongMode l: Long) {}
fun takeStr(@StrMode s: String) {}

fun testWrongConstant(v: View, ctx: Context, unknownInt: Int, unknownStr: String) {
    // IntDef non-flag
    takeMode(MODE_A)
    takeMode(MODE_B)
    takeMode(MODE_OTHER)
    takeMode(1)
    takeMode(99)
    takeMode(MODE_A or MODE_B)
    takeMode(unknownInt)

    // IntDef flag = true
    takeFlags(FLAG_1)
    takeFlags(FLAG_1 or FLAG_2)
    takeFlags(0)
    takeFlags(-1)
    takeFlags(FLAG_BAD)
    takeFlags(FLAG_1 or FLAG_BAD)
    takeFlags(1)
    takeFlags(unknownInt)

    // LongDef
    takeLong(LONG_A)
    takeLong(99L)
    takeLong(1L)

    // StringDef
    takeStr(STR_A)
    takeStr("a")
    takeStr("bad")
    takeStr(unknownStr)

    // Android SDK external @IntDef annotations
    v.setVisibility(View.VISIBLE)
    v.setVisibility(View.GONE)
    v.setVisibility(42)
    v.setVisibility(0)
    Toast.makeText(ctx, "hi", Toast.LENGTH_SHORT)
    Toast.makeText(ctx, "hi", 5)
}
