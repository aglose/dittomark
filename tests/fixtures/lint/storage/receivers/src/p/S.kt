package p

import java.io.File

class Other { fun getUsableSpace() = 1L; val usableSpace = 1 }

class Holder(private val file: File) {
    val prop: File = file
    fun m() = prop.usableSpace + file.hashCode()
}

fun f(file: File, any: Any, nf: File?, other: Other) {
    val a = file.usableSpace
    val b = file.getUsableSpace()
    val c = File("x").usableSpace
    val d = File("x").getUsableSpace()
    val e = (any as File).usableSpace
    val g = nf?.usableSpace
    val h = nf!!.usableSpace
    val i = Other().getUsableSpace()
    val i2 = other.usableSpace
    val j = java.io.File("y").usableSpace
    val m = file::getUsableSpace
    val o = file
        .usableSpace
    file.usableSpace.toString()
    var q = 0L
    q = file.usableSpace
    val typed: File = file
    typed.usableSpace
}

class Twice(val file: File, val space: Long = File("t").usableSpace)

fun args(file: File) = file.usableSpace + File("a").getUsableSpace()
