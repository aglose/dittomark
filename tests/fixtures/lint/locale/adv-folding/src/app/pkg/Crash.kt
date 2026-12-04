package app.pkg

// lint crashes on a blank margin prefix (and gives up the rest of the file)
fun crash() = String.format("%d".trimMargin(" "), 1)
