package c23

val nonNullableArray = arrayOf("string", "bar")
val otherNonNullableArray = arrayOf("foobar")
val strings = listOfNotNull("string", *nonNullableArray, "foo", *otherNonNullableArray)
