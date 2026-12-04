package other

fun <T> mutableStateOf(value: T): T = value

val notCompose = mutableStateOf(0)
val qualifiedOther = other.mutableStateOf(1)
