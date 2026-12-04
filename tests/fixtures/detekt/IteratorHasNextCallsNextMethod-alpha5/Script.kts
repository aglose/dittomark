class S : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

val o = object : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

object So : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}
