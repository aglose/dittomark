package adversarial

class Aliases {
    @Suppress("PropertyName") val Not_Suppressed_By_Alias = 1
    @Suppress("detekt:PropertyName") val Not_Suppressed_By_Prefixed_Alias = 1
    @Suppress("VariableNaming") val Suppressed_By_Id = 1
    val Reported = 1
}
