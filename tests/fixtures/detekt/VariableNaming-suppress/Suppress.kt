package adversarial

// How detekt reads @Suppress: the argument's text with `detekt:`/`detekt.` and the quotes taken
// off must be the id, an alias, the rule set, `<set>:<id>`, `<set>.<id>` or all/ALL/All, and the
// annotation must be written `Suppress` or `SuppressWarnings` exactly.
fun suppressions() {
    @Suppress("naming:VariableNaming") val Suppressed_Set_Colon_Rule = 1
    @Suppress("naming.VariableNaming") val Suppressed_Set_Dot_Rule = 1
    @Suppress("detekt:naming:VariableNaming") val Suppressed_Full = 1
    @Suppress("detekt.naming.VariableNaming") val Suppressed_Full_Dots = 1
    @Suppress("DETEKT:VariableNaming") val Suppressed_Upper_Prefix = 1
    @Suppress("naming:PropertyName") val Not_Suppressed_Set_Alias = 1
    @kotlin.Suppress("VariableNaming") val Not_Suppressed_Qualified = 1
    @java.lang.SuppressWarnings("VariableNaming") val Not_Suppressed_Qualified_Warnings = 1
    @Suppress(names = ["VariableNaming"]) val Not_Suppressed_Named_Array = 1
    @Suppress(*["VariableNaming"]) val Not_Suppressed_Spread = 1
    @Suppress(names = arrayOf("VariableNaming")) val Not_Suppressed_ArrayOf = 1
    @Suppress("Variable" + "Naming") val Not_Suppressed_Concatenated = 1
    @Suppress("""VariableNaming""") val Suppressed_Raw_String = 1
    @Suppress("All") val Suppressed_Capital_All = 1
    @Suppress("aLL") val Not_Suppressed_Mixed_All = 1
    @Suppress(" VariableNaming") val Not_Suppressed_Padded = 1
    @SuppressLint("VariableNaming") val Not_Suppressed_Lint = 1
    @Suppress("Variable${""}Naming") val Not_Suppressed_Template = 1
}
