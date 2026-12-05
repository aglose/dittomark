package c39

// Nullable element types, projections and other element types.
fun nullableElement(a: Array<Int?>, b: Array<Int?>?) {}

fun projections(a: Array<out Int>, b: Array<in Int>, c: Array<out Any>) {}

fun others(a: Array<UInt>, b: Array<Unit>, c: Array<Char>, d: Array<String?>) {}

fun qualified(a: kotlin.Array<kotlin.Int>, b: List<Array<Long>>, c: Map<String, Array<Short>>) {}

fun <T> generic(a: Array<T>, b: Array<in T>) {}

fun <T : Number> bounded(a: Array<T>) {}

val explicitNullable = arrayOf<Int?>(1, null)
val inferredNullable = arrayOf(1, null)
fun inferredNullableParam(x: Int?) = arrayOf(x)
val qualifiedCall = kotlin.arrayOf<Byte>()
val qualifiedEmpty = kotlin.emptyArray<Byte>()
