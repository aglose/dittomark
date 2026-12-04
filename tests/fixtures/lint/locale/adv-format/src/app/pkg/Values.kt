package app.pkg

fun values(x: Int) {
    String.format("%" + 1, 1)
    String.format("%" + 'd', 1)
    String.format("%d" + 1, 1)
    String.format("${1}%d", 1)
    String.format("%d".trimIndent(), 1)
    String.format("%d", 1)
    String.format("""%${'$'}d""", 1)
    String.format("%,d", 1)
    String.format("%-5.2f", 1.0)
    String.format("%b %c %x %o %s %h %a", 1)
    String.format("%A", 1.0)
    String.format("%<d", 1)
    String.format("%10s", "x")
    String.format("%B", true)
    String.format("%S", "x")
    String.format("%X", 1)
    String.format("abc %", 1)
    String.format("%tF", 1)
    String.format("%Td", 1)
    String.format("%2\$tY", 1)
    String.format("% d", 1)
    String.format(args = arrayOf(1), format = "%d")
    String.format(*arrayOf("%d"))
    String.`format`("%d", 1)
    `String`.format("%d", 1)
    String?.format("%d", 1)
    String.format("%d", *arrayOf(1))
    String.format("%d", 1).let { it }
    error(String.format("%d", 1))
    run { String.format("%d", 1) }
    val s = { String.format("%d", 1) }
}
