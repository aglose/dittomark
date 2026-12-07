package unnecsafecall

import kotlin.requireNotNull as reqNN

class Node(val next: Node?, val name: String)

fun requireNotNull(x: Any?) = x

fun test(n: Node?, nn: Node) {
    // Positive cases
    val p1 = n?.next!!
    val p2 = n?.next?.name!!
    val p3 = kotlin.requireNotNull(n?.next)
    val p4 = kotlin.checkNotNull(n?.next?.name)
    val p5 = kotlin.requireNotNull(n?.next) { "must not be null" }
    val p6 = kotlin.checkNotNull(value = n?.next)
    val p7 = reqNN(n?.next)
    val p8 = nn?.next!! // even if nn is non-null, detekt's visitPostfixExpression only checks SafeQualified

    // Negative cases
    val n1 = n!!.next
    val n2 = (n?.next)!! // parenthesized
    val n3 = kotlin.requireNotNull(n).next
    val n4 = kotlin.requireNotNull((n?.next))
    val n5 = requireNotNull(n?.next) // shadowed local requireNotNull!
    val n6 = kotlin.checkNotNull(n?.next ?: nn)
    println("$p1 $p2 $p3 $p4 $p5 $p6 $p7 $p8")
    println("$n1 $n2 $n3 $n4 $n5 $n6")
}

@Suppress("UnnecessaryChainedSafeCall")
fun suppressed(n: Node?) = n?.next!!
