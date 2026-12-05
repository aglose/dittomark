package c20

val nonNullableArray = arrayOf("string", "bar")
val strings = listOfNotNull(*nonNullableArray)
