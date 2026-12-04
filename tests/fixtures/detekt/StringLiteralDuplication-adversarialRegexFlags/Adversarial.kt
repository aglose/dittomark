package fixtures.stringliteralduplication.adversarial.regexflags

// The pattern starts with (?i).

val ascii = listOf("LOREM and IPSUM", "lorem ipsum", "Lorem Ipsum", "lorem")
val accents = listOf("élan!", "éLAN!", "élan", "elan!")
val classes = listOf("abc7", "ABC7", "aBcDeF7", "abg7", "ABG7")
val kelvin = listOf("kelvin", "KELVIN", "Kelvin", "kelvim")
val ranges = listOf("strase", "STRASE", "straTe", "straße", "straſe")
val categories = listOf("ABC1", "abc1", "aBc1", "É1", "é1", "1")
val negated = listOf("ABC2", "abc2", "1232", "É2", "é2")
val digits = listOf("x1y", "X1Y", "x١y")
val newline = """lorem
ipsum"""
