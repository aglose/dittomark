package c7

sealed class SealedClass {
    abstract suspend fun bar(): Int
    class Subclass : SealedClass() {
        override suspend fun bar(): Int = 0
    }
}
