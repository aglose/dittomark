package fixtures.sld.unterminated

// Strings the lexer ends at the line break: the content runs to it, with no closing quote.
val a = "lorem ipsum
val b = "lorem ipsum"
val c = "
val d = "x${1}
val e = "y$
val h = "lorem ipsum
val i = "x${1}
val g = """raw

end