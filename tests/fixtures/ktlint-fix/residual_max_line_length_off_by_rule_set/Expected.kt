package p

class Owner(
    val firstValue: Int,
    val secondValue: Int
) : Base(firstValue)

open class Base(
    val v: Int
)

fun someFunctionName(
    firstArgument: Int,
    secondArgument: Int
): Int = firstArgument

fun callers(list: List<Int>): Int {
    val x = someFunctionName(111111111, 222222222) + someFunctionName(444444444, 555555555) + 1
    val y = list
        .map { it + 1 }
        .filter { it > 2 }
        .map { it * 2 }
        .first()
    val z = list.fold(0) { accumulatorValue, elementValue -> accumulatorValue + elementValue }
    return x + y + z
}

val longProperty: Int = someFunctionName(111111111, 222222222) + 333333333 + 444444444
