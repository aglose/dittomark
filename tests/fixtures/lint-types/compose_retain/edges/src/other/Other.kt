package other

fun <T> retain(calculation: () -> T): T = calculation()
