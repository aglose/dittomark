package test.pkg

fun <T> retain(calculation: () -> T): T = calculation()

fun <T> retain(key: String, calculation: () -> T): T = calculation()
