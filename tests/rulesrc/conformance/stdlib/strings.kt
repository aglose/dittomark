// Conformance cases for the P-stdlib rows: String and CharSequence members (UTF-16 units, Kotlin's own algorithms)
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// strings.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
// parses the `t("id") { expr }` lines below, evaluates each expression through the builtin table
// with a fake Host, renders the value as `show` does, and compares it with the .out line.
// A `u(...)` case is not run here: the rows must REFUSE it (a stop), because the JVM's answer
// depends on static types a run-time value does not carry.

import kotlin.math.abs

fun esc(s: String): String {
    val sb = StringBuilder()
    for (c in s) {
        when {
            c == '\\' -> sb.append("\\\\")
            c == '"' -> sb.append("\\\"")
            c == '\n' -> sb.append("\\n")
            c == '\r' -> sb.append("\\r")
            c == '\t' -> sb.append("\\t")
            c.code in 0x20..0x7e -> sb.append(c)
            else -> sb.append("\\u" + c.code.toString(16).uppercase().padStart(4, '0'))
        }
    }
    return sb.toString()
}

fun show(v: Any?): String = when (v) {
    null -> "null"
    is String -> "\"" + esc(v) + "\""
    is Char -> "'" + esc(v.toString()) + "'"
    is Long -> v.toString() + "L"
    is Int, is Boolean, is Double -> v.toString()
    is Unit -> "Unit"
    is Map<*, *> -> "map{" + v.entries.joinToString(", ") { show(it.key) + "=" + show(it.value) } + "}"
    is Set<*> -> "set[" + v.joinToString(", ") { show(it) } + "]"
    is Iterable<*> -> "[" + v.joinToString(", ") { show(it) } + "]"
    is Pair<*, *> -> "(" + show(v.first) + ", " + show(v.second) + ")"
    is Triple<*, *, *> -> "(" + show(v.first) + ", " + show(v.second) + ", " + show(v.third) + ")"
    is Map.Entry<*, *> -> "entry(" + show(v.key) + ", " + show(v.value) + ")"
    is IndexedValue<*> -> "iv(" + v.index + ", " + show(v.value) + ")"
    is MatchResult -> "match(" + show(v.value) + ", " + v.range.first + ".." + v.range.last + ")"
    is Regex -> "regex(" + show(v.pattern) + ")"
    is Sequence<*> -> "SEQUENCE!"
    else -> v.toString()
}

fun t(id: String, f: () -> Any?) {
    try {
        println("$id: " + show(f()))
    } catch (e: Throwable) {
        println("$id: !" + e.javaClass.simpleName)
    }
}

@Suppress("UNUSED_PARAMETER")
fun u(id: String, f: () -> Any?) {}

fun main() {
    t("length.ascii") { "abc".length }
    t("length.empty") { "".length }
    t("length.surrogate") { "a😀b".length }
    t("length.accent") { "é".length }
    t("lastIndex.1") { "abc".lastIndex }
    t("lastIndex.empty") { "".lastIndex }
    t("indices.1") { "abc".indices }
    t("indices.empty") { "".indices }
    t("get.1") { "abc"[1] }
    t("get.oob") { "abc"[5] }
    t("get.neg") { "abc"[-1] }
    t("get.lone.surrogate") { "a😀"[1] }
    t("get.after.pair") { "a😀"[2] }
    t("getOrNull.1") { "abc".getOrNull(1) }
    t("getOrNull.last") { "abc".getOrNull(2) }
    t("getOrNull.oob") { "abc".getOrNull(3) }
    t("getOrNull.neg") { "abc".getOrNull(-1) }
    t("getOrNull.empty") { "".getOrNull(0) }
    t("getOrNull.lone.surrogate") { "a😀".getOrNull(1) }
    t("getOrNull.after.pair") { "a😀".getOrNull(3) }
    t("isEmpty.1") { "".isEmpty() }
    t("isEmpty.2") { " ".isEmpty() }
    t("isNotEmpty.1") { "a".isNotEmpty() }
    t("isNotEmpty.2") { "".isNotEmpty() }
    t("isBlank.1") { " \t\n".isBlank() }
    t("isBlank.nbsp") { " ".isBlank() }
    t("isBlank.figure.space") { " ".isBlank() }
    t("isBlank.zero.width") { "​".isBlank() }
    t("isBlank.empty") { "".isBlank() }
    t("isBlank.letter") { " a ".isBlank() }
    t("isNotBlank.1") { " a ".isNotBlank() }
    t("isNotBlank.2") { "  ".isNotBlank() }
    t("isNullOrEmpty.null") { (null as String?).isNullOrEmpty() }
    t("isNullOrEmpty.empty") { "".isNullOrEmpty() }
    t("isNullOrEmpty.text") { "a".isNullOrEmpty() }
    t("isNullOrEmpty.list") { emptyList<Int>().isNullOrEmpty() }
    t("isNullOrEmpty.nullist") { (null as List<Int>?).isNullOrEmpty() }
    t("isNullOrEmpty.map") { mapOf(1 to 2).isNullOrEmpty() }
    t("isNullOrBlank.null") { (null as String?).isNullOrBlank() }
    t("isNullOrBlank.blank") { "  ".isNullOrBlank() }
    t("isNullOrBlank.text") { " a".isNullOrBlank() }
    t("orEmpty.string") { "x".orEmpty() }
    t("orEmpty.list") { listOf(1).orEmpty() }
    u("orEmpty.null") { (null as String?).orEmpty() }
    t("ifEmpty.empty") { "".ifEmpty { "d" } }
    t("ifEmpty.text") { "x".ifEmpty { "d" } }
    t("ifEmpty.list") { emptyList<Int>().ifEmpty { listOf(9) } }
    t("ifEmpty.list.full") { listOf(1).ifEmpty { listOf(9) } }
    t("ifBlank.blank") { " ".ifBlank { "d" } }
    t("ifBlank.text") { "x".ifBlank { "d" } }
    t("startsWith.1") { "abc".startsWith("ab") }
    t("startsWith.2") { "abc".startsWith("bc") }
    t("startsWith.empty") { "abc".startsWith("") }
    t("startsWith.longer") { "ab".startsWith("abc") }
    t("startsWith.ic") { "ABC".startsWith("ab", ignoreCase = true) }
    t("startsWith.ic.positional") { "ABC".startsWith("ab", true) }
    t("startsWith.ic.off") { "ABC".startsWith("ab") }
    t("startsWith.char") { "abc".startsWith('a') }
    t("startsWith.char.no") { "abc".startsWith('b') }
    t("startsWith.char.ic") { "Abc".startsWith('a', true) }
    t("startsWith.char.empty") { "".startsWith('a') }
    t("startsWith.index") { "abc".startsWith("bc", 1) }
    t("startsWith.index.oob") { "abc".startsWith("a", 5) }
    t("startsWith.index.neg") { "abc".startsWith("a", -1) }
    t("startsWith.index.ic") { "aBc".startsWith("BC", 1, true) }
    t("startsWith.sharp.s") { "Straße".startsWith("STRASSE", true) }
    t("endsWith.1") { "abc".endsWith("bc") }
    t("endsWith.2") { "abc".endsWith("ab") }
    t("endsWith.empty") { "abc".endsWith("") }
    t("endsWith.longer") { "bc".endsWith("abc") }
    t("endsWith.ic") { "ABC".endsWith("bc", ignoreCase = true) }
    t("endsWith.char") { "abc".endsWith('c') }
    t("endsWith.char.empty") { "".endsWith('c') }
    t("endsWith.char.ic") { "abC".endsWith('c', true) }
    t("contains.1") { "abc".contains("bc") }
    t("contains.2") { "abc".contains("cb") }
    t("contains.empty") { "abc".contains("") }
    t("contains.ic") { "ABC".contains("bc", ignoreCase = true) }
    t("contains.char") { "abc".contains('b') }
    t("contains.char.ic") { "aBc".contains('b', true) }
    t("contains.regex") { "abc123".contains(Regex("[0-9]+")) }
    t("contains.regex.no") { "abc".contains(Regex("[0-9]+")) }
    t("contains.operator.in") { 'b' in "abc" }
    t("contains.operator.in.string") { "bc" in "abc" }
    t("contains.turkish") { "I".contains("i", true) }
    t("indexOf.1") { "abcabc".indexOf("bc") }
    t("indexOf.from") { "abcabc".indexOf("bc", 2) }
    t("indexOf.none") { "abc".indexOf("x") }
    t("indexOf.empty") { "abc".indexOf("") }
    t("indexOf.empty.from.end") { "abc".indexOf("", 3) }
    t("indexOf.empty.from.past") { "abc".indexOf("", 10) }
    t("indexOf.neg.from") { "abc".indexOf("a", -5) }
    t("indexOf.char") { "abcabc".indexOf('c') }
    t("indexOf.char.from") { "abcabc".indexOf('c', 3) }
    t("indexOf.char.ic") { "abcABC".indexOf('C', 0, true) }
    t("indexOf.ic") { "xxABC".indexOf("abc", 0, true) }
    t("indexOf.ic.empty.past") { "abc".indexOf("", 10, true) }
    t("indexOf.surrogate") { "a😀b".indexOf("b") }
    t("indexOf.surrogate.char") { "a😀b".indexOf('b') }
    t("lastIndexOf.1") { "abcabc".lastIndexOf("bc") }
    t("lastIndexOf.from") { "abcabc".lastIndexOf("bc", 3) }
    t("lastIndexOf.none") { "abc".lastIndexOf("x") }
    t("lastIndexOf.empty") { "abc".lastIndexOf("") }
    t("lastIndexOf.char") { "abcabc".lastIndexOf('a') }
    t("lastIndexOf.char.from") { "abcabc".lastIndexOf('a', 2) }
    t("lastIndexOf.ic") { "abcABC".lastIndexOf("bc", 5, true) }
    t("lastIndexOf.char.ic") { "abcABC".lastIndexOf('a', 5, true) }
    t("lastIndexOf.neg.from") { "abc".lastIndexOf("a", -1) }
    t("substring.from") { "abcdef".substring(2) }
    t("substring.range") { "abcdef".substring(1, 4) }
    t("substring.empty") { "abcdef".substring(3, 3) }
    t("substring.end") { "abcdef".substring(6) }
    t("substring.oob") { "abcdef".substring(7) }
    t("substring.reversed") { "abcdef".substring(4, 2) }
    t("substring.neg") { "abcdef".substring(-1) }
    t("substring.end.oob") { "abcdef".substring(0, 7) }
    t("substring.surrogate") { "a😀b".substring(1, 3) }
    t("substring.half.pair") { "a😀b".substring(1, 2) }
    t("substringBefore.1") { "a.b.c".substringBefore(".") }
    t("substringBefore.char") { "a.b.c".substringBefore('.') }
    t("substringBefore.missing") { "abc".substringBefore(".") }
    t("substringBefore.missing.value") { "abc".substringBefore(".", "none") }
    t("substringBefore.named") { "abc".substringBefore(".", missingDelimiterValue = "none") }
    t("substringBefore.start") { ".abc".substringBefore(".") }
    t("substringAfter.1") { "a.b.c".substringAfter(".") }
    t("substringAfter.char") { "a.b.c".substringAfter('.') }
    t("substringAfter.missing") { "abc".substringAfter(".") }
    t("substringAfter.missing.value") { "abc".substringAfter(".", "none") }
    t("substringAfter.end") { "abc.".substringAfter(".") }
    t("substringBeforeLast.1") { "a.b.c".substringBeforeLast(".") }
    t("substringBeforeLast.char") { "a.b.c".substringBeforeLast('.') }
    t("substringBeforeLast.missing") { "abc".substringBeforeLast(".") }
    t("substringBeforeLast.missing.value") { "abc".substringBeforeLast(".", "none") }
    t("substringAfterLast.1") { "a.b.c".substringAfterLast(".") }
    t("substringAfterLast.char") { "a.b.c".substringAfterLast('.') }
    t("substringAfterLast.missing") { "abc".substringAfterLast(".") }
    t("substringAfterLast.missing.value") { "abc".substringAfterLast(".", "none") }
    t("substringAfterLast.multi") { "a::b::c".substringAfterLast("::") }
    t("removePrefix.1") { "prefix-name".removePrefix("prefix-") }
    t("removePrefix.no") { "name".removePrefix("prefix-") }
    t("removePrefix.whole") { "abc".removePrefix("abc") }
    t("removeSuffix.1") { "name.kt".removeSuffix(".kt") }
    t("removeSuffix.no") { "name".removeSuffix(".kt") }
    t("removeSuffix.whole") { "abc".removeSuffix("abc") }
    t("removeSuffix.longer") { "c".removeSuffix("abc") }
    t("removeSurrounding.same") { "\"abc\"".removeSurrounding("\"") }
    t("removeSurrounding.pair") { "<abc>".removeSurrounding("<", ">") }
    t("removeSurrounding.no") { "abc".removeSurrounding("\"") }
    t("removeSurrounding.short") { "\"".removeSurrounding("\"") }
    t("removeSurrounding.double") { "\"\"".removeSurrounding("\"") }
    t("trim.1") { "  ab c \n".trim() }
    t("trim.empty") { "   ".trim() }
    t("trim.nbsp") { " ab ".trim() }
    t("trim.chars") { "\"ab\"".trim('"') }
    t("trim.chars.two") { "-_ab_-".trim('-', '_') }
    t("trim.predicate") { "123ab456".trim { it.isDigit() } }
    t("trim.none") { "ab".trim() }
    t("trimStart.1") { "  ab ".trimStart() }
    t("trimStart.char") { "xxabxx".trimStart('x') }
    t("trimStart.predicate") { "123ab".trimStart { it.isDigit() } }
    t("trimEnd.1") { "  ab ".trimEnd() }
    t("trimEnd.char") { "xxabxx".trimEnd('x') }
    t("trimEnd.predicate") { "ab123".trimEnd { it.isDigit() } }
    t("lowercase.1") { "AbC".lowercase() }
    t("lowercase.dotted.i") { "İ".lowercase() }
    t("lowercase.final.sigma") { "ΑΣ".lowercase() }
    t("lowercase.sigma.mid") { "ΣΑ".lowercase() }
    t("lowercase.sharp.s") { "ß".lowercase() }
    t("lowercase.accent") { "É".lowercase() }
    t("lowercase.title") { "ǅ".lowercase() }
    t("lowercase.empty") { "".lowercase() }
    t("uppercase.1") { "AbC".uppercase() }
    t("uppercase.sharp.s") { "ß".uppercase() }
    t("uppercase.dotless.i") { "ı".uppercase() }
    t("uppercase.accent") { "é".uppercase() }
    t("uppercase.ligature") { "ﬁ".uppercase() }
    t("uppercase.title") { "ǅ".uppercase() }
    t("reversed.1") { "abc".reversed() }
    t("reversed.empty") { "".reversed() }
    t("reversed.pair") { "a😀b".reversed() }
    t("reversed.lone") { "a\uDE00".reversed() }
    t("padStart.1") { "7".padStart(3, '0') }
    t("padStart.default") { "7".padStart(3) }
    t("padStart.long") { "abcd".padStart(2) }
    t("padStart.neg") { "a".padStart(-1) }
    t("padEnd.1") { "7".padEnd(3, '.') }
    t("padEnd.default") { "7".padEnd(3) }
    t("padEnd.long") { "abcd".padEnd(2) }
    t("repeat.1") { "ab".repeat(3) }
    t("repeat.zero") { "ab".repeat(0) }
    t("repeat.neg") { "ab".repeat(-1) }
    t("replace.string") { "a.b.c".replace(".", "-") }
    t("replace.string.none") { "abc".replace("x", "-") }
    t("replace.char") { "a.b.c".replace('.', '-') }
    t("replace.ic") { "aAbB".replace("a", "x", ignoreCase = true) }
    t("replace.char.ic") { "aAbB".replace('a', 'x', true) }
    t("replace.empty.old") { "abc".replace("", "-") }
    t("replace.overlap") { "aaaa".replace("aa", "b") }
    t("replace.remove") { "abc".replace("b", "") }
    t("replace.regex") { "a1b22c".replace(Regex("[0-9]+"), "#") }
    t("replace.regex.empty") { "abc".replace(Regex("x*"), "-") }
    t("replace.regex.lambda") { "a1b22c".replace(Regex("[0-9]+")) { it.value + "!" } }
    u("replace.regex.dollar") { "ab".replace(Regex("a"), "\$0\$0") }
    u("replace.regex.backslash") { "ab".replace(Regex("a"), "\\\\") }
    t("replaceFirst.string") { "a.b.c".replaceFirst(".", "-") }
    t("replaceFirst.char") { "a.b.c".replaceFirst('.', '-') }
    t("replaceFirst.ic") { "aAbB".replaceFirst("A", "x", true) }
    t("replaceFirst.none") { "abc".replaceFirst("x", "-") }
    t("replaceFirst.regex") { "a1b22c".replaceFirst(Regex("[0-9]+"), "#") }
    t("replaceFirstChar.upper") { "name".replaceFirstChar { it.uppercase() } }
    t("replaceFirstChar.char") { "name".replaceFirstChar { it.uppercaseChar() } }
    t("replaceFirstChar.empty") { "".replaceFirstChar { it.uppercase() } }
    t("replaceFirstChar.sharp.s") { "ßx".replaceFirstChar { it.uppercase() } }
    t("split.string") { "a,b,c".split(",") }
    t("split.char") { "a,b,c".split(',') }
    t("split.trailing") { "a,b,".split(",") }
    t("split.leading") { ",a".split(",") }
    t("split.only") { ",".split(",") }
    t("split.none") { "abc".split(",") }
    t("split.empty.input") { "".split(",") }
    t("split.multichar") { "a--b--c".split("--") }
    t("split.limit") { "a,b,c,d".split(",", limit = 2) }
    t("split.limit.one") { "a,b,c".split(",", limit = 1) }
    t("split.limit.zero") { "a,b,".split(",", limit = 0) }
    t("split.ic") { "aXbxc".split("x", ignoreCase = true) }
    t("split.limit.neg") { "a,b".split(",", limit = -1) }
    t("split.regex") { "a1b22c".split(Regex("[0-9]+")) }
    t("split.regex.limit") { "a1b2c3d".split(Regex("[0-9]"), 3) }
    t("split.regex.empty.match") { "abc".split(Regex("")) }
    t("split.regex.none") { "abc".split(Regex(",")) }
    t("split.regex.leading") { "1a".split(Regex("[0-9]")) }
    t("split.regex.trailing") { "a1".split(Regex("[0-9]")) }
    u("split.empty.delimiter") { "abc".split("") }
    u("split.two.delimiters") { "a,b;c".split(",", ";") }
    t("lines.1") { "a\nb\nc".lines() }
    t("lines.crlf") { "a\r\nb\rc\n".lines() }
    t("lines.empty") { "".lines() }
    t("lines.only.newline") { "\n".lines() }
    t("lines.double") { "a\n\nb".lines() }
    t("lineSequence.1") { "a\r\nb".lineSequence().toList() }
    t("trimIndent.1") { "\n    a\n      b\n    ".trimIndent() }
    t("trimIndent.mixed") { "  a\n b\n   c".trimIndent() }
    t("trimIndent.blank.lines") { "\n  a\n\n  b\n".trimIndent() }
    t("trimIndent.none") { "a\nb".trimIndent() }
    t("trimIndent.empty") { "".trimIndent() }
    t("trimMargin.1") { "\n    |a\n    |b\n    ".trimMargin() }
    t("trimMargin.custom") { "\n  >a\n  >b".trimMargin(">") }
    t("trimMargin.no.margin") { "a\n|b".trimMargin() }
    t("trimMargin.blank") { "|a\n  \n|b".trimMargin() }
    t("plus.string") { "a".plus("b") }
    t("plus.int") { "a".plus(1) }
    t("plus.null") { "a".plus(null) }
    t("plus.char") { "a".plus('b') }
    t("plus.list") { "a".plus(listOf(1)) }
    t("toString.int") { 5.toString() }
    t("toString.null") { (null as Any?).toString() }
    t("toString.list") { listOf(1, 2).toString() }
    t("toString.string") { "a".toString() }
    t("toString.char") { 'c'.toString() }
    t("toString.map") { mapOf("a" to 1).toString() }
    t("toString.pair") { (1 to "a").toString() }
    t("toString.bool") { true.toString() }
    t("toString.long") { 5L.toString() }
    t("equals.string") { "a".equals("a") }
    t("equals.string.no") { "a".equals("b") }
    t("equals.ic") { "aBc".equals("AbC", ignoreCase = true) }
    t("equals.ic.positional") { "aBc".equals("AbC", true) }
    t("equals.ic.off") { "aBc".equals("AbC") }
    t("equals.ic.length") { "ab".equals("abc", true) }
    t("equals.int") { 5.equals(5) }
    t("equals.list") { listOf(1).equals(listOf(1)) }
    t("equals.char.ic") { 'a'.equals('A', true) }
    t("equals.null") { "a".equals(null) }
    t("contentEquals.1") { "abc".contentEquals("abc") }
    t("contentEquals.ic") { "abc".contentEquals("ABC", true) }
    t("contentEquals.no") { "abc".contentEquals("abd") }
    t("hashCode.1") { "hello".hashCode() }
    t("hashCode.empty") { "".hashCode() }
    t("hashCode.long") { "The quick brown fox jumps over the lazy dog".hashCode() }
    t("hashCode.surrogate") { "a😀".hashCode() }
    t("matches.regex") { "abc123".matches(Regex("[a-z]+[0-9]+")) }
    t("matches.regex.partial") { "abc123x".matches(Regex("[a-z]+[0-9]+")) }
    t("matches.infix") { "abc" matches Regex("a.c") }
    t("toRegex.1") { "a+".toRegex() }
    t("toRegex.matches") { "a+".toRegex().matches("aaa") }
    t("toRegex.option") { "a".toRegex(RegexOption.IGNORE_CASE).matches("A") }
    t("compareTo.string") { "a".compareTo("c") }
    t("compareTo.string.length") { "ab".compareTo("a") }
    t("compareTo.string.equal") { "abc".compareTo("abc") }
    t("compareTo.string.case") { "B".compareTo("a") }
    t("compareTo.string.surrogate") { "～".compareTo("😀") }
}
