package other.ann

annotation class CompileTimeConstant

fun log(msg: String) {}

fun otherLog(@CompileTimeConstant msg: String) {}

fun realLog(@com.google.errorprone.annotations.CompileTimeConstant msg: String) {}

val otherTop = "o"
var otherVar = "v"
