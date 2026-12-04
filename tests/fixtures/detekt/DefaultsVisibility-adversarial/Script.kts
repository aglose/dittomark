internal object ScriptDefaults

@Composable
fun Script() {
    ScriptDefaults
}

object ScriptPublicDefaults

@Composable
private fun ScriptPublic() {
    ScriptPublicDefaults
}

fun outer() {
    object InnerDefaults

    @Composable
    fun Inner() {
        InnerDefaults
    }
}

class C {
    internal object MemberDefaults

    @Composable
    fun Member() {
        MemberDefaults
    }
}
