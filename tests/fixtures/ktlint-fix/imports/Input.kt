package test.pkg

import java.util.Date
import java.io.File
import java.util.UUID

@Suppress("ktlint:standard:no-semi")
fun keepSemi(f: File): String {
    val a = f.name;
    return a
}

fun dropSemi(u: UUID): String {
    val d = Date()
    val b = u.toString();
    return b + d.time
}
