package cases

// --- the opening does not start the line ---

val a01 = """
Hello world!
""".trimIndent()

val a02 = """
Hello world!
How are you?
""".trimIndent()

val a03 = $$"""
Hello world!
""".trimIndent()

val a04 = """
 Hello world!
    How are you?
""".trimIndent()

val a05 = """
     Hello world!
     How are you?
""".trimIndent()

val a06 = """
      Hello world!
    How are you?
""".trimIndent()

val a07 = """
    Hello world!
    
    How are you?
""".trimIndent()

val a08 = """
    Hello world!

    How are you?
""".trimIndent()

val a09 = """
    Hello world!
  
""".trimIndent()

val a10 = """
    Hello world!
    How are you?
    """.trimIndent()

// --- the opening starts the line ---

val b01 =
    """
    Hello world!
    """.trimIndent()

val b02 =
    """
    Hello world!
    How are you?
    """.trimIndent()

val b03 =
    """
     Hello world!
        How are you?
    """.trimIndent()

val b04 =
    """
         Hello world!
         How are you?
    """.trimIndent()

val b05 =
    """
          Hello world!
        How are you?
    """.trimIndent()

val b06 =
    """
        Hello world!
        How are you?
    """.trimIndent()

val b07 =
    """
        Hello world!
        How are you?
        """.trimIndent()

val b08 =
    """
        Hello world!
        How are you?
  """.trimIndent()

// --- ignored ---

val c01 = """
Hello world!
"""

val c02 = """Hello world!"""

val c03 = "Hello world!"

val c04 = """
""".trimIndent()

val c05 = """Hello world!""".trimIndent()

val c06 = """
Hello world!
""".length

val c07 = ("""
Hello world!
""").trimIndent()

val c08 = """
Hello world!
""".customTrim()

// --- missing line breaks ---

val d01 = """Hello world!
    Hola mundo!
""".trimIndent()

val d02 = """
    Hello world!
    Hola mundo!""".trimIndent()

val d03 = """Hello world!
    Hola mundo!""".trimIndent()

val d04 = """
    Hello world!
    Hola mundo!
""".trimIndent()

val d05 = """  
    spaces after the opening quotes
  """.trimIndent()

val d06 = """ 	
    a tab after the opening quotes
	""".trimIndent()

val d07 = """$name
    a template first
""".trimIndent()

val d08 = """
    a template last
$name""".trimIndent()

val d09 = """
    a long template last
${name}""".trimIndent()

val d10 = """
    a quote last
"""".trimIndent()

val d11 = """"
    a quote first
""".trimIndent()

val d12 = """$
    a dollar first
""".trimIndent()

val d13 = """
    a dollar last
    $""".trimIndent()

val d14 = """ 
    a no-break space after the opening quotes
""".trimIndent()

val d15 = """${
    "the first break is in a template"
}
""".trimIndent()

val d16 = $$"""Hello
    multi-dollar, not surrounded
""".trimIndent()

// --- other methods and shapes ---

val e01 = """
|Hello world!
""".trimMargin()

val e02 = """
    |Hello world!
""".trimMargin()

val e03 = """
    >Hello world!
  """.trimMargin(">")

val e04 = """
        Hello world!
"""?.trimIndent()

val e05 = """
        Hello world!
""".trimIndent().length

val e06 = """
        Hello world!
""".`trimIndent`()

val e07 = """
        Hello world!
""".trimIndent

val e08 = """
        Hello world!
"""
    .trimIndent()

val e09 = """
        Hello world!
""" . trimIndent()

// --- blank and whitespace-only lines ---

val f01 = """
    Hello world!
   
  x
 	
	
""".trimIndent()

val f02 = """
        Hello world!
    
""".trimIndent()

val f03 = """
        Hello world!
     
""".trimIndent()

val f04 = """
        Hello world!

        How are you?
""".trimIndent()

val f05 = """
        Hello world!
        How are you?

""".trimIndent()

val f06 = """
    Hello world!
   
   x
 
""".trimIndent()

val f07 = """
    
""".trimIndent()

val f08 = """
   
""".trimIndent()

val f09 = """
     
""".trimIndent()

// --- tabs ---

val g01 = """
	Hello world!
""".trimIndent()

val g02 = """
				Hello world!
""".trimIndent()

val g03 = """
					Hello world!
""".trimIndent()

val g04 = """
  	 Hello world!
	 	  How are you?
""".trimIndent()

// --- templates and nesting ---

val name = "x"

val h01 = """
    Hello $name
    Hello ${name}
    Hello ${
  name
    }
""".trimIndent()

val h02 = """
    Hello ${
        """
        inner
        """.trimIndent()
    }
""".trimIndent()

val h03 = """
    "quoted" ""twice""
    back\slash $ dollar
""".trimIndent()

fun call(s: String, t: String = "") = s

fun nested() {
    val a = """
        Hello world!
    """.trimIndent()
    val b = """
    Hello world!
    """.trimIndent()
    val c = """
            Hello world!
        """.trimIndent()
    call(
        """
            Hello world!
        """.trimIndent(),
        """
        Hello world!
            """.trimIndent(),
    )
    call("""
        Hello world!
    """.trimIndent())
    call(s = """
            Hello world!
        """.trimIndent())
    val list = listOf(1).map {
        """
            $it
        """.trimIndent()
    }
    if (true) {
        return call("""
              a
            b
              c
        """.trimIndent())
    }
    val twoOnALine = call("""
        one
    """.trimIndent(), """
      two
      """.trimIndent())
    val afterAnother = """
        one
    """.trimIndent() + """
        two
    """.trimIndent()
}

class Indented {
    val query = """
        SELECT *
          FROM t
         WHERE x = 1
    """.trimIndent()

    val over = """
            SELECT *
              FROM t
    """.trimIndent()

    val under = """
      SELECT *
    FROM t
  WHERE x = 1
  """.trimIndent()

    @Suppress("MultilineRawStringIndentation")
    val suppressed = """
    SELECT *
        """.trimIndent()

    companion object {
        const val K = """
        constant
        """
    }
}

fun String.customTrim() = this
