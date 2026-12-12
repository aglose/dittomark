// Declarations whose type is inferred: only the compiler knows it.
package typedprobe

fun compute() = true

fun computeNullable(x: Boolean) = if (x) true else null

val inferredCall = compute()
val inferredStdlib = listOf(1).isEmpty()
val inferredNull = null
val inferredIf = if (topFlag) true else null
val inferredGetter get() = true
val inferredLazy by lazy { true }
val inferredNot = !topFlag
val inferredCompare = 1 < 2
val inferredIs = "x" is String
val inferredElvis = (null as Boolean?) ?: false
val inferredNullCall = computeNullable(true)
val inferredInt = 1 + 2
val inferredString = "a" + "b"
val inferredList = listOf(true)
val inferredAlias: Flag = compute()
val inferredFromProperty = topFlag
val inferredFromNullable = topNullable

class InferredMembers {
    val fromCall = compute()
    val fromLiteral = true
    val fromGetter get() = false
    val delegated by lazy { false }
    val fromOther = fromLiteral
    var mutable = true
}

fun localInferred(x: Boolean) {
    val local = true
    val localCall = compute()
    val localIf = if (x) true else null
    val localNot = !x
    val localMap = listOf(1).map { it > 0 }
    val localFirst = localMap.first()
}
