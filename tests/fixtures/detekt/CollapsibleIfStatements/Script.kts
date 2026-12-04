val a = true
val b = false
if (a) {
    if (b) println()
}
if (a) { if (b) println() } else println()
val x = if (a) { if (b) 1 }
fun f() { if (a) { if (b) println() } }
