package c21

val nullableArray = arrayOf("string", null)
val nonNullableArray = arrayOf("string", "bar")
val strings = listOfNotNull("string", *nonNullableArray, "foo", *nullableArray)
