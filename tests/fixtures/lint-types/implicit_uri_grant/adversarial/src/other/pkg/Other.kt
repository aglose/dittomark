package other.pkg

import android.net.Uri

/** A same-named class from another package: not android.content.Intent. */
class Intent(val action: String) {
    fun putExtra(key: String, value: Uri): Intent = this
}

/** A same-named scope function from another package. */
inline fun <T> T.apply(block: T.() -> Unit): T {
    block()
    return this
}

object OtherConsts {
    const val SEND = "android.intent.action.SEND"
    const val STREAM = "android.intent.extra.STREAM"
    const val NEW_TASK = 0x10000000
    const val READ = 1
}

fun startActivity(i: Any?) {}
