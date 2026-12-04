package adversarial

// A companion block (a Kotlin 2.3 preview) is not a declaration of the class body.
data class WithCompanionBlock(val x: Int) {
    companion {
        fun inBlock() {}
        var inBlockVar = 1
    }
    fun f() {}
    var y = 1
}
