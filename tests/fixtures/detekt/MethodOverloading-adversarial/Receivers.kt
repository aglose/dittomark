package fixtures.methodoverloading.adversarial

// allowedOverloads is 1: a name declared twice is reported, with the key detekt builds for it.

annotation class Ann

class Scope

// Context receivers and parameters are not the extension receiver.
context(Scope) fun ctx() {}
context(Scope) fun ctx(i: Int) {}

context(scope: Scope) fun ctxParameter() {}
context(scope: Scope) fun ctxParameter(i: Int) {}

context(Scope) fun String.ctxExt() {}
context(Scope) fun String.ctxExt(i: Int) {}

// Receivers in parentheses.
fun (String).paren() {}
fun (String).paren(i: Int) {}

fun (String)?.parenNullable() {}
fun (String)?.parenNullable(i: Int) {}

fun ((String)).parenTwice() {}
fun (String).parenTwice(i: Int) {}
fun String.parenTwice(i: String) {}
fun ((String)).parenTwice(i: Long) {}

// Nullable receivers, spaced in every way.
fun String??.twiceNullable() {}
fun String??.twiceNullable(i: Int) {}

fun Int? .spaceAfter() {}
fun Int? .spaceAfter(i: Int) {}
fun Int?.spaceAfter(i: String) {}

fun Int ?.spaceBefore() {}
fun Int ?.spaceBefore(i: Int) {}
fun Int?.spaceBefore(i: String) {}

fun Int ? . spaceAround() {}
fun Int ? . spaceAround(i: Int) {}

fun Int?
    .newlineBeforeDot() {}
fun Int?
    .newlineBeforeDot(i: Int) {}

fun Int?.
    newlineAfterDot() {}
fun Int?.
    newlineAfterDot(i: Int) {}

fun Int /* c */ ? /* d */ . commented() {}
fun Int /* c */ ? /* d */ . commented(i: Int) {}

// Generics.
fun <T> T?.genericNullable() {}
fun <T> T?.genericNullable(i: Int) {}

fun <T : Any> (T & Any).definitelyNotNull() {}
fun <T : Any> (T & Any).definitelyNotNull(i: Int) {}

fun <K, V> Map<K, List<V>>?.nested() {}
fun <K, V> Map<K, List<V>>?.nested(i: Int) {}

fun Array<out String>.projection() {}
fun Array<out String>.projection(i: Int) {}
fun Array<*>.projection(i: String) {}
fun Array<*>.projection(i: Long) {}

fun List</* c */Int>.commentInside() {}
fun List</* c */Int>.commentInside(i: Int) {}

// Function types.
fun (suspend () -> Unit).suspending() {}
fun (suspend () -> Unit).suspending(i: Int) {}

fun (String.(Int) -> Unit)?.withReceiver() {}
fun (String.(Int) -> Unit)?.withReceiver(i: Int) {}

fun ((Int) -> (Int) -> Unit).curried() {}
fun ((Int) -> (Int) -> Unit).curried(i: Int) {}

// Qualified and annotated.
fun String.Companion.companion() {}
fun String.Companion.companion(i: Int) {}

fun kotlin.String?.qualifiedNullable() {}
fun kotlin.String?.qualifiedNullable(i: Int) {}

fun @Ann String?.annotated() {}
fun @Ann String?.annotated(i: Int) {}

fun @receiver:Ann @Ann String.annotatedTwice() {}
fun @receiver:Ann @Ann String.annotatedTwice(i: Int) {}

fun dynamic.dyn() {}
fun dynamic.dyn(i: Int) {}

// The key is one string: a quoted name can collide with a receiver and a name.
fun String.collide() {}
fun `String.collide`() {}

fun `Int?.collide`() {}
fun Int?.collide() {}

// Modifiers, type parameters and a where clause around the name.
private inline fun <reified T> List<T>.modifiers() where T : Any {}
internal suspend fun <T> List<T>.modifiers(i: Int) {}

operator fun Scope.plus(i: Int) = i
infix fun Scope.plus(i: String) = i

// A receiver over two lines: the key has a line break in it.
fun Map<String,
    Int>.twoLines() {}
fun Map<String,
    Int>.twoLines(i: Int) {}
