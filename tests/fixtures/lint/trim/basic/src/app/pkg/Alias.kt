package app.pkg

import kotlin.text.isWhitespace as ws

fun alias(s: String) {
    val a = s.trim { it.ws() }
    val c = s.trim { it.isWhitespace() }
}
