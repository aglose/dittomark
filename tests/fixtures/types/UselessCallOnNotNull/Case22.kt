package c22

val nonNullableArray = arrayOf("string", "bar")
val strings = listOfNotNull("string", *nonNullableArray, null)
