val a1 = (true && false) || false
val a2 = (true && false) || (false && true) // 2 warnings when disallowed
val b = false || (true && false)
val c = (true || false) && false // parens required
