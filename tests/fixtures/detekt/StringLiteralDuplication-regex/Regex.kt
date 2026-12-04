package fixtures.stringliteralduplication

val str1 = "lorem" + "lorem" + "lorem"
val str2 = "ipsum" + "ipsum" + "ipsum"
// The whole string must match.
val str3 = "lorem ipsum" + "lorem ipsum" + "lorem ipsum"
val str4 = "key-12" + "key-12" + "key-12"
val str5 = "Key-12" + "Key-12" + "Key-12"
// With no minimum length, the empty string and short ones count.
val empty = "" + "" + ""
val short = "a" + "a" + "a"
val raw = """""" + """""" + ""
