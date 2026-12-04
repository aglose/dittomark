package cases

// Issue 6: no modifiers on lambda parameters: these lambdas have no parameters at all.
val a = { @Suppress("x") IT -> println(IT) }
val b = { a, @Suppress("x") B -> a }
val c = { F, G -> F }

// Issue 14: `object :` in a block is an object literal, whatever is in front of it.
fun objects() {
    @Suppress("x") object : Runnable { override fun run() {} }
    object Named {}
}
