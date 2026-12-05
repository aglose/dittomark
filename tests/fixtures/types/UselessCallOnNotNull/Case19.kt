package c19

val nullableArray = arrayOf("string", null)
val strings = listOfNotNull(*nullableArray)
