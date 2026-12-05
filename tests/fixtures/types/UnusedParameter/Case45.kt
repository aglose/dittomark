package c45

// A parameter of a function type with a receiver is called on a receiver.
fun <T> testWith(receiver: T, block: T.() -> Unit, unused: T.() -> Unit) {
    receiver.block()
}

class Scope

fun build(scope: Scope, content: Scope.(Int) -> Unit, other: Scope.() -> Unit) {
    scope.content(1)
    scope.toString()
}

// Not the parameter: a member of that name.
class Holder(val size: Int)

fun measure(holder: Holder, size: Int): Int {
    return holder.size
}

// `@Suppress` by the rule's aliases.
fun suppressed(@Suppress("UNUSED_PARAMETER") a: Int, @Suppress("unused") b: Int, @Suppress("UnusedParameter") c: Int, d: Int) {
}
