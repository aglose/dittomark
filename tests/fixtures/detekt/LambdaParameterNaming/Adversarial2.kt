package lam

annotation class Ann

val a = { (@Ann A, b): Pair<Int, Int> -> }
val b = { (A, @Ann B) -> }
val c = { x: Int, (Y, z) -> }
val d = { A -> }; val e = { B: Int, C: Int, -> }
val g = { _, B -> }
val h = { `A`, `b` -> }
val l = { A: Int, B -> 1 }
val m = { (A, b) -> 1 }
val n = { (A, b), (C, d) -> 1 }
val o = { ((A, b), C) -> 1 }
val p = { (A, b): Pair<Int, Int>, C: Int -> 1 }
val q = { A: Int, vararg B: Int -> 1 }
val r = { A: Int, B: Int = 1 -> 1 }
val s = { A: Int -> { B: Int -> { (C, d): Pair<Int, Int> -> 1 } } }
val t = { A, B -> }
val u = { A,
    B,
    c ->
}
val v = { A
    ->
}
val w = { A: () -> Unit, B: (Int) -> (Int) -> Int -> }
val x = { A: suspend () -> Unit -> }
val y = { A: Int.(String) -> Unit -> }
val z = { A: Map<String, (Int) -> Unit> -> }
val aa = { A: (Int) -> Unit?, B -> }
val ab = { (A: Int, b: String) -> }
val ac = { (A: () -> Unit, b) -> }
val ad = { A: dynamic -> }
val ae = { A: Array<out Any?>?, B: List<*> -> }
val af = { A: @Ann () -> Unit -> }
val ag = { A: (@Ann Int) -> Unit, B -> }
