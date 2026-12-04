// Issue 35a: a declaration is not a branch.
fun f(a: Boolean) { if (a) val x = if (a) 1 }
