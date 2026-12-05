package c19

data class GenericClass<T>(val wrapped: T) {
    companion object {
        fun <T> genericClass(wrapped: T): GenericClass<T> {
            return GenericClass(wrapped)
        }
        fun genericClass(): GenericClass<String> {
            return GenericClass("wrapped")
        }
    }
}
