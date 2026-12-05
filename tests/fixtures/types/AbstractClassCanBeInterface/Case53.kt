package c53

sealed class MyError : Throwable() {
    data class FirstType(val first: String) : MyError()
    data class SecondType(val second: Int) : MyError()
}
