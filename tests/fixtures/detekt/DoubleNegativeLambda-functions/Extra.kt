// Cases beyond the Spec: the order negations are listed in, which calls count as negative,
// which lambdas are looked at.

fun order(list: List<String>, other: List<String>) {
    // Children before their parent: a call is listed after the negations inside it.
    list.none { check(!it.isEmpty()).isNotBlank() }
    list.none { it.isNotEmpty() && !it.isBlank() }
    list.none { !it.isBlank() && it.isNotEmpty() }
    list.none { it.filterNot { c -> c != 'a' }.isNotEmpty() }
    list.none { item -> other.none { it != item } }
    list.none { if (it !in other) it !is CharSequence else it !== "" }
    list.none { !(it.isNotEmpty() != other.isNotEmpty()) }
    list.none {
        val notEmpty = it.isNotEmpty()
        val different = it != "x"
        notEmpty && !different
    }
    "".takeUnless { it.isNotEmpty() || !it.isBlank() || it != "a" || it !== "b" || it !in other || it as Any !is String }
}

fun whenConditions(list: List<Any>, other: List<Any>) {
    list.none {
        when (it) {
            !in other -> true
            !is String -> false
            else -> true
        }
    }
    list.none {
        when (it) {
            !is String -> false
            else -> true
        }
    }
    list.none {
        when (it) {
            in other -> isNotIn(it)
            !in other.filter { o -> o != it } -> !true
            else -> true
        }
    }
    list.none {
        when {
            it !in other -> true
            else -> it is String
        }
    }
}

fun negativeCalls(list: List<String>, s: String) {
    // The whole text of a call is cut at lower-to-upper case changes; a piece must be a part.
    list.none { it.isNotEmpty() }
    list.none { it.isNot() }
    list.none { it.not() }
    list.none { not() }
    list.none { not(it) }
    list.none { it.Not() }
    list.none { it.nonEmpty() }
    list.none { nonNull(it) }
    list.none { it.isNON() }
    list.none { it.isNONEmpty() }
    list.none { it.isNOTEmpty() }
    list.none { it.notEmpty() }
    list.none { it.cannot() }
    list.none { it.cannotBe() }
    list.none { it.isNotable() }
    list.none { it.isNot_Empty() }
    list.none { it.isNot1() }
    list.none { it.is_not_empty() }
    list.none { it.isÉNot() }
    list.none { it.isNotÉmpty() }
    // The text includes arguments and nested lambdas.
    list.none { check(it.isNotEmpty) }
    list.none { check(isNot) }
    list.none { check(isNotX) }
    list.none { check("isNotEmpty") }
    list.none { check("is Not Empty") }
    list.none { check(s = "aNot") }
    list.none { it.filter { c -> c.isNotX }.any() }
    list.none { it.let { x -> x.isNotEmpty() }.any() }
    list.none { it.isNotEmpty }
    list.none { isNot }
    list.none { check(/* isNot */ it) }
}

fun whichLambdas(list: List<String>, s: String?) {
    // Only a trailing lambda, and only the first.
    list.none({ !it.isEmpty() })
    list.none(predicate = { !it.isEmpty() })
    list.none() { !it.isEmpty() }
    list.none<String> { !it.isEmpty() }
    list.none label@{ !it.isEmpty() }
    list.none @Suppress("x") { !it.isEmpty() }
    twoLambdas({ !it.isEmpty() }) { it.isEmpty() }
    list.none(fun(it: String): Boolean { return !it.isEmpty() })
    list.none(String::isNotEmpty)
    list.none()
    // The callee, as written.
    none { !true }
    takeUnless { !true }
    s?.takeUnless { !it.isEmpty() }
    s!!.takeUnless { !it.isEmpty() }
    (list).none { !it.isEmpty() }
    list.`none` { !it.isEmpty() }
    list.None { !it.isEmpty() }
    list.noneOf { !it.isEmpty() }
    list.any { !it.isEmpty() }
    list.filterNot { !it.isEmpty() }
    this.none { !it }
    kotlin.collections.emptyList<String>().none { !it.isEmpty() }
    // Not negations.
    list.none { it.isEmpty() }
    list.none { it!!.isEmpty() }
    list.none { it == "" }
    list.none { it in list }
    list.none { -it.length > 0 }
    list.none { it.length.inv() > 0 }
    list.none { "!$it" == "!=" }
    list.none { /* !it */ true }
    list.none { }
}

@Suppress("DoubleNegativeLambda")
fun suppressed(list: List<String>) {
    list.none { !it.isEmpty() }
}

fun suppressedStatement(list: List<String>) {
    @Suppress("DoubleNegativeLambda")
    list.none { !it.isEmpty() }
    @Suppress("DoubleNegativeLambda")
    val x = list.none { !it.isEmpty() }
}

fun twoLambdas(a: (String) -> Boolean, b: (String) -> Boolean) = a("") && b("")
fun none(block: () -> Boolean) = block()
fun takeUnless(block: () -> Boolean) = block()
