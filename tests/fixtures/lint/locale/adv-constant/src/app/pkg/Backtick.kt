package app.pkg

import java.util.Locale
import java.util.Locale.getDefault as gd

val bt1 = Locale.`getDefault`()
val bt2 = `Locale`.getDefault()
val bt3 = java.util.`Locale`.getDefault()
val aliasFun = gd()
val safe = Locale?.getDefault()
