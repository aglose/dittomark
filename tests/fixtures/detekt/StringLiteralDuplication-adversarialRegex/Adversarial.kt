package fixtures.stringliteralduplication.adversarial.regex

// allowedDuplications is 0 and no length is too short: a string is reported unless the
// pattern matches all of it.

val quantified = listOf("AB_C12", "A", "A1", "__", "ab", "AB12x", "ÀB")
val dot = listOf("multi-line", "multiline", "multi line x")
val dotNewline = """multi
line"""
val dotCarriage = "multi\rline"
val word = listOf("hello!", "héllo!", "hello_1!", "hel lo!", "!", "日本!")
val digit = listOf("100%", "١٢٣%", "%", "1.5%")
val space = listOf("a b", "a	b", "a b", "a b", "ab")
val spaceNewline = """a
b"""
val negated = listOf("ABC 123?", "abc?", "ÉÉ?", "?")
val negatedNewline = """AB
CD?"""
val category = listOf("Hello#", "Élan#", "hello#", "HEllo#", "H#", "Ǆa#")
val escaped = listOf("a ${1} b", "a $x b", "a {1} b", "\${")
val x = 1
val backslash = listOf("line\n", "line\t", "\n", "n")
val classSpecials = listOf("...", "$$", "]]", "--", ".$]-", "\\", "[")
val alternation = listOf("abf", "abcdf", "abef", "abcdef", "abcf", "abcd")
val lazy = listOf("xy", "xxxy", "y", "xyy")
val possessive = listOf("za", "zzza", "zz")
val negativeLookahead = listOf("oh yes", "no yes", "yes", "noyes", "ono yes")
val positiveLookahead = listOf("a@b.com", "ab.com", "@.com", "a@b.org")
val counted = listOf("oop", "oopp", "ooppp", "op", "oopq")
val anchors = listOf("anch", "anchor", " anch")
val boundary = listOf("word,", "sword,", "word ,")
val literalDot = listOf("t.e", "tae", "t..e")
val classWithEscape = listOf("a&b_c;", "a-b;", ";", "é;")
val nonSpace = listOf("a	b", "a 	b", "a	", "é	ü")
val star = listOf("+", "abc+", "abd+", "++")
val count3 = listOf("abc~", "ab~", "é1_~", "abcd~", "😀😀😀~")
val count4 = "😀😀😀😀~"
val empty = ""
val blank = " "
