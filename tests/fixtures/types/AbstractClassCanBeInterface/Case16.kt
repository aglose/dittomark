package c16

abstract class AccountScope {
    abstract fun validate()

    constructor() {
        println("setup")
    }
}
