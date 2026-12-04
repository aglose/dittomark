package cases

// Issue 53: an annotation right after `return` is its label.
fun f(): Int { var i = 0; return @Suppress("x") i++ }
