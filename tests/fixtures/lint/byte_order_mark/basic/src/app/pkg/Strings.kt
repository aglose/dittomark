package app.pkg

val a = "x﻿y"
// comment ﻿
val b = 1 /* ﻿ */

class C {
    fun f() = "﻿﻿"
}

@Suppress("ByteOrderMark")
val s = "﻿"

