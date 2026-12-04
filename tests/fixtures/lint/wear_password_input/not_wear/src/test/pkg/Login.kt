package test.pkg

import android.annotation.SuppressLint
import android.text.InputType
import android.text.InputType.TYPE_NUMBER_VARIATION_PASSWORD
import android.view.inputmethod.EditorInfo
import android.widget.EditText

fun use(i: Int) {}

class Login(val e: EditText) {
    val a = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
    fun setup() {
        use(TYPE_NUMBER_VARIATION_PASSWORD)
        use(android.text.InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD)
        use(EditorInfo.TYPE_TEXT_VARIATION_WEB_PASSWORD)
        use(InputType.TYPE_TEXT_VARIATION_NORMAL)
        e.setInputType(InputType.TYPE_TEXT_VARIATION_PASSWORD)
        var c = 0
        c = InputType.TYPE_TEXT_VARIATION_PASSWORD
        c += InputType.TYPE_TEXT_VARIATION_PASSWORD
        when (c) { InputType.TYPE_TEXT_VARIATION_PASSWORD -> {} }
        val s = "${InputType.TYPE_TEXT_VARIATION_PASSWORD}"
        val x = InputType::TYPE_TEXT_VARIATION_PASSWORD
        val y = Local.TYPE_TEXT_VARIATION_PASSWORD
        val z = android.view.inputmethod.EditorInfo.TYPE_NUMBER_VARIATION_PASSWORD
        val w = InputType?.TYPE_TEXT_VARIATION_PASSWORD
    }

    @SuppressLint("WearPasswordInput")
    fun suppressed() = InputType.TYPE_TEXT_VARIATION_PASSWORD
}

object Local {
    const val TYPE_TEXT_VARIATION_PASSWORD = 1
    fun f() = TYPE_TEXT_VARIATION_PASSWORD
}
