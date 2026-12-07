package elsewhen

enum class CrossEnum { A, B }
sealed class CrossSealed {
    data object One : CrossSealed()
}
