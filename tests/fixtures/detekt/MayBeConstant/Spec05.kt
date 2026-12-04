object Something {
    const val a = 0
}
val p = Pair(Something.a, Something.a + Something.a)
val p2 = emptyList<Int>().plus(Something.a)
