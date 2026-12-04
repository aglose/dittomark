package test.pkg

import android.text.InputType as IT
import android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD as PW

fun aliased(): Int = IT.TYPE_TEXT_VARIATION_PASSWORD or PW
fun unresolved(): Int = InputType.TYPE_TEXT_VARIATION_PASSWORD
