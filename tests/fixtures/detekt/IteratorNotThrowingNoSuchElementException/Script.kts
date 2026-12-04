class S : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 0
}

val o = object : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 0
}
