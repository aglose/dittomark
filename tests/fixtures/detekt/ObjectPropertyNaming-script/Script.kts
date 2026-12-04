val _scriptProperty = 1

object ScriptObject {
    val _inScriptObject = 1
    const val _CONST = 1
}

fun scriptFunction() = object {
    val _inScriptFunction = 1
}

val scriptLiteral = object {
    val _inScriptProperty = 1
}
