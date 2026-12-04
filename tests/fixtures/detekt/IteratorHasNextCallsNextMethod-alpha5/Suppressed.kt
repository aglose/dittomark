package suppressed

@Suppress("potential-bugs")
class BySet : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = 1
}

@Suppress("standard-library")
class ByLaterSet : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = 1
}
