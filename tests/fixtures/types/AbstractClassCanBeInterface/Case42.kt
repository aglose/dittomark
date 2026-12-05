package c42

fun computeSomething(): Int = 456 * 789

sealed class Result {
    open val x: Int get() = computeSomething()
    data class Success(val data: Int, override val x: Int) : Result()
    data class Failure(val reason: String) : Result()
}
