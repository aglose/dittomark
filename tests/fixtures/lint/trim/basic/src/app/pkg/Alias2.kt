package app.pkg

import kotlin.text.trim as tr

fun alias2(s: String) {
    val b = s.tr { it <= ' ' }
    val c = s.trim { it <= ' ' }
    val d = s.tr({ c -> c.isWhitespace() }, )
}
