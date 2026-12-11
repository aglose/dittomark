// Conformance cases for the P-stdlib rows: kotlin.text.Regex over src/regex.rs (no capture groups)
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// regex.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("pattern.1") { Regex("a+").pattern }
    t("toString.1") { Regex("a+").toString() }
    t("options.ignore.case") { Regex("abc", RegexOption.IGNORE_CASE).matches("ABC") }
    t("options.ignore.case.unicode") { Regex("\u00e9", RegexOption.IGNORE_CASE).matches("\u00c9") }
    t("options.set") { Regex("a.b", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE)).matches("A\nB") }
    t("options.multiline") { Regex("^b$", RegexOption.MULTILINE).containsMatchIn("a\nb\nc") }
    t("options.multiline.off") { Regex("^b$").containsMatchIn("a\nb\nc") }
    t("options.literal") { Regex("a.b", RegexOption.LITERAL).matches("a.b") }
    t("options.literal.no") { Regex("a.b", RegexOption.LITERAL).matches("axb") }
    t("options.dot.default") { Regex("a.b").matches("a\rb") }
    t("options.dot.matches.all") { Regex("a.b", RegexOption.DOT_MATCHES_ALL).matches("a\rb") }
    t("syntax.error") { Regex("(") }
    t("syntax.error.class") { Regex("[a-") }
    t("matches.1") { Regex("[a-z]+").matches("abc") }
    t("matches.partial") { Regex("[a-z]+").matches("abc1") }
    t("matches.infix") { Regex("a.c") matches "abc" }
    t("matches.empty") { Regex("").matches("") }
    t("containsMatchIn.1") { Regex("[0-9]+").containsMatchIn("ab12") }
    t("containsMatchIn.no") { Regex("[0-9]+").containsMatchIn("ab") }
    t("containsMatchIn.anchored") { Regex("^a").containsMatchIn("ba") }
    t("find.value") { Regex("[0-9]+").find("ab123c45")!!.value }
    t("find.range") { Regex("[0-9]+").find("ab123c45")!!.range }
    t("find.none") { Regex("[0-9]+").find("abc") }
    t("find.start") { Regex("[0-9]+").find("ab123c45", 5)!!.value }
    t("find.start.range") { Regex("[0-9]+").find("ab123c45", 5)!!.range }
    t("find.start.anchor") { Regex("^a").find("aa", 1) }
    t("find.start.lookbehind") { Regex("(?<=a)b").find("ab", 1)!!.range }
    t("find.start.oob") { Regex("a").find("abc", 4) }
    t("find.start.neg") { Regex("a").find("abc", -1) }
    t("find.empty.match") { Regex("x*").find("abc")!!.range }
    t("find.show") { Regex("b+").find("abbbc") }
    t("find.safe.value") { Regex("z").find("abc")?.value }
    t("find.surrogate") { Regex("b").find("a\uD83D\uDE00b")!!.range }
    t("find.surrogate.dot") { Regex(".").find("\uD83D\uDE00x")!!.range }
    t("find.surrogate.start") { Regex("x").find("\uD83D\uDE00x", 2)!!.range }
    t("findAll.values") { Regex("[0-9]+").findAll("a1b22c333").map { it.value }.toList() }
    t("findAll.ranges") { Regex("[0-9]+").findAll("a1b22c333").map { it.range }.toList() }
    t("findAll.none") { Regex("[0-9]+").findAll("abc").toList().size }
    t("findAll.empty.matches") { Regex("x*").findAll("abc").map { it.range.first }.toList() }
    t("findAll.empty.and.nonempty") { Regex("a*").findAll("baac").map { it.range }.toList() }
    t("findAll.start") { Regex("[0-9]").findAll("123", 1).map { it.value }.toList() }
    t("findAll.count") { Regex("a").findAll("banana").count() }
    t("findAll.first") { Regex("a").findAll("banana").first().range }
    t("findAll.surrogate") { Regex("[a-z]").findAll("a\uD83D\uDE00b").map { it.range.first }.toList() }
    t("matchEntire.1") { Regex("[a-z]+").matchEntire("abc") }
    t("matchEntire.partial") { Regex("[a-z]+").matchEntire("abc1") }
    t("matchEntire.value") { Regex("[a-z]+[0-9]").matchEntire("abc1")!!.value }
    t("matchEntire.range") { Regex("[a-z]+[0-9]").matchEntire("abc1")!!.range }
    t("replace.literal") { Regex("[0-9]+").replace("a1b22", "#") }
    t("replace.none") { Regex("[0-9]+").replace("abc", "#") }
    t("replace.empty.matches") { Regex("x*").replace("abc", "-") }
    t("replace.lambda") { Regex("[0-9]+").replace("a1b22") { "<" + it.value + ">" } }
    t("replace.lambda.range") { Regex("[0-9]+").replace("a1b22") { it.range.first.toString() } }
    t("replace.lambda.empty.match") { Regex("x*").replace("ab") { "-" } }
    t("replace.lambda.none") { Regex("[0-9]+").replace("abc") { "!" } }
    t("replace.lambda.end") { Regex("[0-9]*").replace("a1") { "<" + it.value + ">" } }
    u("replace.dollar") { Regex("a").replace("ab", "\$0\$0") }
    u("replace.backslash") { Regex("a").replace("ab", "\\\\") }
    t("replaceFirst.literal") { Regex("[0-9]+").replaceFirst("a1b22", "#") }
    t("replaceFirst.none") { Regex("[0-9]+").replaceFirst("abc", "#") }
    t("split.1") { Regex("[,;]").split("a,b;c") }
    t("split.trailing") { Regex(",").split("a,b,") }
    t("split.limit") { Regex(",").split("a,b,c", 2) }
    t("split.limit.one") { Regex(",").split("a,b,c", 1) }
    t("split.none") { Regex(",").split("abc") }
    t("split.empty.pattern") { Regex("").split("abc") }
    t("split.leading.match") { Regex("a").split("abc") }
    t("split.limit.neg") { Regex(",").split("a,b", -1) }
    t("escape.1") { Regex.escape("a.b*c") }
    t("escape.quote.end") { Regex.escape("a\\Eb") }
    t("escape.matches") { Regex(Regex.escape("a.b")).matches("a.b") }
    t("escape.matches.no") { Regex(Regex.escape("a.b")).matches("axb") }
    t("unicode.class") { Regex("\\p{L}+").matches("\u00e9a") }
    t("word.ascii") { Regex("\\w+").matches("caf\u00e9") }
    t("lookahead") { Regex("a(?=b)").find("ab")!!.range }
    u("groupValues") { Regex("(a)(b)").find("ab")!!.groupValues }
    u("groups") { Regex("(a)(b)").find("ab")!!.groups }
    u("destructured") { Regex("(a)(b)").find("ab")!!.destructured }
    t("options.comments") { Regex("a b # comment", RegexOption.COMMENTS).matches("ab") }
    t("options.unix.lines") { Regex("a.b", RegexOption.UNIX_LINES).matches("a\rb") }
    t("options.unix.lines.newline") { Regex("a.b", RegexOption.UNIX_LINES).matches("a\nb") }
}
