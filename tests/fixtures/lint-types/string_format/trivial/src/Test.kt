package test.pkg

import java.util.Date
import java.util.Locale

fun test(name: String, n: Int, flag: Boolean, d: Date): String {
    val a = String.format("hello %s", name)
    val b = String.format("hello %S", name)
    val c = String.format(Locale.US, "%s %c", name, 'x')
    val p = String.format("plain")
    val bo = String.format("%b", flag)
    val javaStr = java.lang.String.format("%b", flag)
    val ext = "hello %s".format(name)
    val cleanInt = String.format("%d", n)
    val cleanWidth = String.format("%10s", name)
    val cleanDate = String.format("%tF", d)
    return a + b + c + p + bo + javaStr + ext + cleanInt + cleanWidth + cleanDate
}
