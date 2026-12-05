package c6

fun f(ca: CharArray, ba: ByteArray, ia: IntArray, ar: Array<Char>, cs: CharSequence) {
    println("$ba $ia $ar $cs")
    println(ba.toString())
    println(ar.toString())
    println(ia.toString() + ba)
    println("" + ar)
}
