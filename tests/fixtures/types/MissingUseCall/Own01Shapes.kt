package own01

import java.io.BufferedReader
import java.io.ByteArrayInputStream
import java.io.Closeable
import java.io.File
import java.io.FileInputStream
import java.io.InputStream
import java.io.StringReader

class Res : Closeable {
    override fun close() {}
    fun read(): Int = 0
    fun self(): Res = this
}

interface Handle : AutoCloseable

class HandleImpl : Handle {
    override fun close() {}
}

fun open(): Res = Res()
fun openHandle(): Handle = HandleImpl()
fun <T : Closeable> generic(t: T): T = t
fun returnsRes() = Res()
fun returnsResDeclared(): Res = Res()
fun takes(r: Res) = r.read()

class Holder {
    val inBody = Res()
    fun member() = Res()
}

fun chains(f: File) {
    Res().read()
    Res().self().read()
    open().read()
    Res().use { it.read() }
    open().self().read()
    FileInputStream(f).buffered().readBytes()
    FileInputStream(f).read()
    ByteArrayInputStream(ByteArray(1)).read()
    StringReader("a").read()
}

fun properties(f: File) {
    val a = Res()
    a.read()
    val b = Res()
    b.use { it.read() }
    val c = open()
    val d = c.self()
    val e = HandleImpl()
    val g = openHandle()
}

fun branches(flag: Boolean): Int {
    val x = if (flag) Res() else open()
    x.use { }
    val y = if (flag) Res() else open()
    if (flag) Res() else open()
    if (flag) {
        println()
        Res()
    }
    return 0
}

fun returning(): Closeable {
    val r = Res()
    return r
}

fun returningExpr() = Res()

fun arguments() {
    takes(Res())
    listOf(Res())
    BufferedReader(StringReader("a")).readLine()
    generic(Res())
    println(Res())
}

fun objects() {
    val o = object : Closeable {
        override fun close() {}
    }
    val p = object : Closeable {
        override fun close() {}
    }
    p.use { }
    run { Res() }
    lazy { Res() }
}

fun notNull(r: Res?) {
    r!!.read()
    open()!!.read()
}

fun usedLater() {
    val first = open()
    open().use { }
    open().self().read()
}
