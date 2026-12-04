package adv

fun id(s: Any?): String = s.toString()

class Base(val s: String) {
    constructor(i: Int) : this("\n\n\n" + i)
}

class Derived : Base("\n\n\n")

enum class En(val s: String) {
    A("\n\n\n"),
    B("\n" + "\n" + "\n"),
}

fun templates(x: String) {
    val a = "a" + "${x + "\n\n\n"}"
    val b = "${'\n'}${'\n'}${'\n'}"
    val c = "${x /* \n\n\n */}"
    val d = "${"\"" + "\""}"
    val e = "$x\n$x\n$x\n"
    val f = "\r\r\r\b\b\'\'\$\$"
    val g = "\u0009\u0009\u0009"
    val h = "\\\\\\"
    val i = "\\n\\n\\n"
    val j = "\"\"\"x"
    val k = "x\"\"\""
    val l = "\"\" \"\""
    val m = "${"${"\n\n\n"}"}"
}

fun raws(x: String) {
    val a = """\n\n\n""" + "\n"
    val b = "\n" + """\n\n\n"""
    val c = "\n\n" + """a""" + "\n"
    val d = """a""" + "\n\n\n"
    val e = x + """\n""" + "\n\n\n"
    val f = """${"\n\n\n"}"""
}

fun comments(x: String) {
    val a = "\n" /* \n\n */ + "\n"
    val b = "\n" + // "\n\n"
        "\n" + "\n"
    val c = /* lead */ "\n\n\n" /* trail */
    val d = (/* in */ "\n\n\n")
}

fun calls(x: String?) {
    val a = x?.replaceIndent("\t\t\t\t")
    val b = (x ?: "").prependIndent("\t\t" + "\t\t")
    val c = x!!.replaceIndent(if (x.isEmpty()) "\t\t\t" else "\n\n\n")
    val d = id(x?.replaceIndent("\t\t\t"))
    val e = listOf("\t\t\t\t").map { x?.prependIndent(it) }
    val f = x?.let { it.replaceIndent() + "\t\t\t\t" }
    val g = { s: String -> s }("\n\n\n")
    val h = x.orEmpty().replaceIndent(
        "\t\t\t\t"
    ).trimEnd('\n', '\n', '\n')
    val i = kotlin.text.StringBuilder("\n\n\n")
}

fun binaries(x: String, n: Int) {
    val a = !("\n\n\n" == x)
    val b = -n + ("\n\n\n".length)
    val c = n.toString() + "\n" + n + "\n" + n + "\n"
    val d = x.plus("\n\n\n")
    val e = "\n\n\n".plus(x)
    val f = ("\n" + "\n") + ("\n")
    val g = x == "\n" || x == "\n\n" || x == "\n\n\n"
    val h = x.length > 0 && "\n\n\n".isNotEmpty()
    val i = x shl "\n\n\n"
    val j = "\n\n" + l@ ("\n" + x)
    val k = (lbl@ ("\n" + "\n" + "\n"))
    val m = "\n" + @Ann ("\n" + "\n")
    val o = x + (x + (x + "\n\n\n"))
    val p = ((x + "\n") + "\n") + "\n"
    val q = x + "\n" + x
    val r = arrayOf("\n" + "\n" + "\n").size + 1
    val s = x + id("\n\n\n" + x) + "\n"
    var t = x
    t += "\n" + "\n\n"
    t = t + "\n\n\n"
}

infix fun String.shl(o: String) = this + o

annotation class Ann

class Members {
    val a: String
        get() = "\n\n\n"
    init {
        println("\t\t\t" + "")
    }
    companion object {
        val b = "\n\n\n"
    }
    fun local() {
        fun inner() = "\n\n\n"
        val o = object { val s = "\n\n\n" }
    }
}

@Suppress("StringShouldBeRawString")
val suppressed = "\n\n\n"

val suppressedPart = "\n" + @Suppress("StringShouldBeRawString") "\n\n"

fun whens(x: String) = when {
    x == "\n\n\n" -> "\t\t\t"
    x in listOf("\n\n\n") -> "\n" + "\n" + "\n"
    else -> try { "\n\n\n" } catch (e: Exception) { "\t" + "\t\t" } finally { "\n\n\n" }
}
