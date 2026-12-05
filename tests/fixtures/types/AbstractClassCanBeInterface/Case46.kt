package c46

const val CONST_VALUE = 123
fun computeSomething(): Int = 456 * 789

sealed class Result {
    abstract val abstractVal: Int
    open val openConstVal: Int = CONST_VALUE
    open val openNonConstVal: Int = computeSomething()
    val finalVal: Int = 789

    data class Success(val data: Int, override val abstractVal: Int) : Result()

    data class Failure(val reason: String) : Result() {
        override val abstractVal: Int = 1234
        override var openConstVal: Int = 56789
            set(value) {
                field = value
                computeSomething()
            }
    }
}
