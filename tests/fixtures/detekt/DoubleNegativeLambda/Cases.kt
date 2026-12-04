// Cases from detekt's DoubleNegativeLambdaSpec (their imports dropped: one file holds them all).

// --- case 1
fun Int.isEven() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { !it.isEven() }

// --- case 2
fun Int.isEven() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { it > 0 && !it.isEven() }

// --- case 3
fun Int.isEven() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { !(it == 0 || it.isEven()) }

// --- case 4
fun Int.isEven() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { it.isEven().takeIf { i -> !i } ?: false }

// --- case 5
fun Int.isEven() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { it.isEven().takeUnless { i -> !i } ?: false }

// --- case 6
fun Int.isNotZero() = this != 0
val rand = Random.Default.nextInt().takeUnless { it.isNotZero() }

// --- case 7
fun Int.isNonNegative() = 0 < this
val rand = Random.Default.nextInt().takeUnless { it.isNonNegative() }

// --- case 8
fun Int.isNotGreaterThan(other: Int) = other < this
val rand = Random.Default.nextInt().takeUnless { it.isNotGreaterThan(0) }

// --- case 9
val rand = Random.Default.nextInt().takeUnless { it != 0 }

// --- case 10
val rand = Random.Default.nextInt().takeUnless { it !== 0 }

// --- case 11
val rand = Random.Default.nextInt().takeUnless { it !in 1..3 }

// --- case 12
val list = listOf(3, "a", true)
val maybeBoolean = list.firstOrNull().takeUnless { it !is Boolean }

// --- case 13
val rand = Random.Default.nextInt().takeUnless { (it > 0).not() }

// --- case 14
fun String.hasAnnotations() = this.contains("annotations")
val nonAnnotated = "".takeUnless { it.hasAnnotations() }

// --- case 15
val x = "".takeUnless { it!!.isEmpty() }

// --- case 16
val isAllEven = listOf(1, 2, 3).none { it % 2 != 0 }

// --- case 17
fun Int.isEven() = this % 2 == 0
val isValid = listOf(1, 2, 3).filterNot { !it.isEven() }

// --- case 18
fun Int.isntOdd() = this % 2 == 0
val rand = Random.Default.nextInt().takeUnless { it.isntOdd() }

// --- case 19
val list: List<Int> = listOf(1, 2, 3)
val rand = Random.Default.nextInt().takeUnless { it !in list && it != 0 }

// --- case 20
fun <T> List<T>.never(predicate: (T) -> Boolean) = this.none(predicate)
val list = listOf(1, 2, 3)
val result = list.never { it != 0 }
