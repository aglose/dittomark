package fixtures.stringshouldberawstring

operator fun String.not() = true
operator fun String.get(index: Int) = this
fun id(string: String) = string

annotation class Ann(val value: String)

fun spec(i: Int, a: String) {
    val v1 = $$"\n\t"
    val v2 = $$$"\n\t"
    val v3 = "\"[^\"\\\\\\n]*(?:\\\\.[^\"\\\\\\n]*)*\""
    val v4 = "{\n" +
        "  \"window\": {\n" +
        "    \"title\": \"Sample Quantum With AI and ML Widget\",\n" +
        "    \"name\": \"main_window\",\n" +
        "    \"width\": 500,\n" +
        "    \"height\": 500\n" +
        "  }\n" +
        "}"
    val v5 = "abc" +
        "efg" +
        "\n\n\n"
    val v6 = "In java new line char is \n"
    val v7 = ("In java new line char is \n")
    val v8 = ("\n") + ("\n") + ("\n")
    val v9 = ("\n" + "\n") + ("\n" + "\n")
    val v10 = ("\n") + ("\n") + ((("\n")))
    val v11 = ("\n") + ((("\n"))) + ("\n")
    val v12 = ((("\n"))) + ("\n") + ("\n")
    val v13 = ("\n") + (
        ("\n") + ("\n")
        )
    val v14 = (
        ("\n") + ("\n")
        ) + ("\n")
    val v15 = "\n \\".isEmpty()

    val n1 = $$"""$literal $$a \n\t"""
    val n2 = $$$"""$$literal $$$a \n\t"""
    val n3 = """\t\t\t"""
    val n4 = """\\\"""
    val n5 = """Normal and long string"""
    val n6 = "Normal and long string"
    val n7 = """In java new line char is \n"""
    val n8 = """This is point number $i In java new line char is \n"""
    val n9 = """
        abc
        efg
        hij
        """
    val n10 = "abc" +
        "efg" +
        "hij"

    val m1 = "\t\t\t"
    val m2 = "\\\\\\"
    val m3 = "abc" + "\n" + "efg" + "\n" + "hij\n"
    val m4 = "In java new line char is \n"
    val m5 = "This is point number $i In java new line char is \n"
    val m6 = "abc" + "\n" + "efg" + "\n" + "hij"
    val m7 = "\n + \n" + """\n\n""" + "\n + \n"
    val m8 = """\n\n""" + "\n + \n" + "\n + \n"
    val m9 = "\n + \n" + "\n + \n" + """\n\n"""
    val m10 = "\n\n" + a + "\n"
    val m11 = "\n" + "\n\n" + a
    val m12 = a + "\n\n" + "\n\n"
}

fun moreSpec() {
    @Suppress("ObjectPropertyName")
    val `"a` = "Random string"
    val testString = "a${`"a`}"
    val totalSize = "\n + \n".length + "\n + \n".length
    val size1 = "\n + \n".length
    val size2 = "\n + \n".length
    val s1 = !"\n\n\n"
    val s2 = "\n\n\n".not()
    val s3 = (!"\n\n").toString() + "\n"
    val s4 = (!"\n\n").toString() + "\n\n\n"
    val s5 = (!"\n\n").toString() + "\n" + "\n"
    val s6 = ((!"\n\n").toString() + "\n") + "\n"
    val s7 = (!"\n\n").toString() + ("\n" + "\n")
    val s8 = (!"\n\n").toString() + ("\n" + "\n") + "\n"
    val s9 = (!("\n\n" + "\n")).toString() + ("\n" + "\n") + "\n"
    val s10 = ((!"\n\n").toString()) + "\n"
    val s11 = "\n\n"[0] + "\n"
    val s12 = ("\n\n"[0]) + "\n"
    val s13 = "\n" + id("\n\n") + "\n"
    val s14 = "\n" + id("\n\n\n") + "\n" + "\n" + "\n"
}

fun comments() {
    // As in case when multiple \n \n \n it checks those
    val size1 = "\nThis rule is awesome\n"

    /**
     * As in case when multiple \n \n \n it checks those
     */
    val size2 = "\nThis rule is awesome\n"

    @Suppress("wierd annotation with\n\n\n")
    val size3 = "This rule is awesome"

    @Suppress("""wierd annotation with\n\n\n""")
    val size4 = "This rule is awesome"
}

fun indents() {
    val x = """
        ...
    """.replaceIndent("\t\t\t\t")
    val y = """
        ...
    """.replaceIndent("\t\t\t\t".also {
        "\t a \n\n"
    })
    val usage = """
        ...
        ${x.prependIndent("\t\t\t\t")}
    """
    val z = "\t\t\t".replaceIndent("")
    val w = x.prependIndent(id("\t\t\t\t"))
    val u = x.prependIndent("\t\t" + "\t\t")
    val t = x.prependIndent { "\t\t\t\t" }
    val s = id(x.prependIndent(listOf("\t\t\t\t")[0]))
    val r = x.prependIndent(indent = "\t\t\t\t")
    val q = replaceIndent("\t\t\t\t")
    val p = x.other.prependIndent("\t\t\t\t").length
    val o = x.prependIndent(object { val v = "\t\t\t\t" }.v)
}

fun onlyQuotes() {
    val triplet = "\"\"\""
    val sextuple = "\"\"\"\"\"\""
    val quadrupleQuintuplePair = "\"\"\"\"" + "\"\"\"\"\""
    val quotesThenOther = "\"\"\"\"" + "\n\n\n"
    val otherThenQuotes = "\n\n\n" + "\"\"\"\""
    val nameThenQuotes = triplet + "\"\"\"\""
    val quotesAndSpace = "\"\"\" "
    val empty = ""
    val emptyPlus = "" + "\n\n\n"
    val prefixedQuotes = $$"\"\"\""
}

fun escapes() {
    val a = "\\n\\n\\n"
    val b = "\\\n\\\n"
    val c = "\r\r\r\r"
    val d = "\b\b\b\b"
    val e = "\$\$\$\$"
    val f = "\'\'\'\'"
    val g = "AAAA"
    val h = "\t\n\\"
    val i = "a\"b\"c\""
    val j = "\\\\"
    val k = "\\\\\\\\\\"
    val l = '\n'.toString() + '\t' + '\\' + '"'
}

fun templates(x: String, list: List<String>) {
    val a = "${"\n\n\n"}"
    val b = "${id("\n")} ${id("\n")} ${id("\n")}"
    val c = "\n${x}\n${x}\n"
    val d = "$x\n$x\n$x\n"
    val e = "${x + "\n\n\n"}"
    val f = "${list.joinToString("\n") { "\t$it\n" }}"
    val g = """${"\n\n\n"}"""
    val h = """${"\n\n\n" + "a"}"""
    val i = "a" + "${"\n\n\n"}"
}

fun operators(x: String?, map: MutableMap<String, String>) {
    var v: String
    v = "\n\n\n"
    v = "\n" + "\n\n"
    v += "\n\n\n"
    val a = x ?: "\n\n\n"
    val b = "\n\n\n" == x
    val c = x == "\n\n\n"
    val d = "\n" to "\n\n"
    val e = x to "\n\n\n"
    val f = "\n\n\n" to x
    val g = "\n\n\n" in listOf(x)
    val h = x in "\n\n\n"
    val i = x !in "\n\n\n"
    val j = "\n".."\n\n"
    val k = x != null && x == "\n\n\n"
    val l = "\n\n\n" as String
    val m = "\n\n\n" is String
    val n = x as? String ?: "\n\n\n"
    val o = "\n\n" + x as String + "\n"
    map["\n\n\n"] = "\n\n\n"
    map["a"] = "\n" + "\n\n"
    val p = "\n" + x + "\n\n"
    val q = x + "\n" + x + "\n\n"
    val r = x + "\n\n\n" + x
    val s = "\n" + ("\n" + x) + "\n"
    val t = (x + "\n") + ("\n" + "\n")
    val u = ("\n" + x) + (x + "\n\n")
    val w = (x + "\n\n\n") + x
    val y = 1 + 2 * 3
}

fun wrapped(x: String) {
    val a = lbl@ "\n\n\n"
    val b = (lbl@ "\n\n\n")
    val c = "\n" + (lbl@ "\n\n")
    val d = (lbl@ "\n") + "\n\n"
    val e = (@Ann("x") "\n\n\n")
    val f = "\n" + (@Ann("\n\n\n") "\n\n")
    val g = x + lbl@ "\n\n\n"
    val h = ((("\n\n\n")))
    val i = (((("\n" + "\n")) + "\n"))
}

fun positions(x: String) {
    id("\n\n\n")
    id(("\n\n\n"))
    id("\n" + "\n" + "\n")
    id(("\n" + "\n" + "\n"))
    listOf("\n\n\n", "\n" + "\n\n", x + "\n\n\n")
    id(string = "\n\n\n")
    val a = if (x == "\n\n\n") "\n\n\n" else "\n" + "\n\n"
    val b = when (x) {
        "\n\n\n" -> "\n\n\n"
        "\n" + "\n\n" -> 1
        else -> "\n\n" + "\n"
    }
    val c = arrayOf("\n\n\n")[0]
    val d = "\n\n\n".length
    val e = ("\n\n" + "\n").length
    val f = "\n\n\n"::class
    val g = { "\n\n\n" }
    val h = fun() = "\n\n\n"
    println("\n\n\n" + x)
    return
}

@Ann("\n\n\n")
class Annotated(val x: String = "\n\n\n") {
    @Ann("\n" + "\n\n")
    val p = "\n\n\n"

    companion object {
        const val C = "\n\n\n"
        const val D = "\n" + "\n" + "\n"
    }
}

fun defaults(x: String = "\n\n\n", y: String = "\n" + "\n\n") = x + y

fun expressionBody() = "\n\n\n"

fun returns(): String {
    return "\n\n\n"
}

fun throws() {
    throw IllegalStateException("\n\n\n")
}

@Suppress("StringShouldBeRawString")
fun suppressed() = "\n\n\n"

fun suppressedInside() {
    @Suppress("StringShouldBeRawString")
    val a = "\n\n\n"
    val b = "\n" +
        @Suppress("StringShouldBeRawString") "\n\n"
}

val topLevel = "\n\n\n"
val topLevelConcat = "\n\n" +
    "\n"
