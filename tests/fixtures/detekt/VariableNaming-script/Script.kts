val ScriptProperty = 1
val scriptProperty = 2
private val _ScriptPrivate = 3
private val _scriptPrivate = 4
const val SCRIPT_CONST = 5
val script_snake = run {
    val InScriptInitializer = 1
    InScriptInitializer
}

fun scriptFunction() {
    val InScriptFunction = 1
}

class ScriptClass {
    val InScriptClass = 1
}

object ScriptObject {
    val InScriptObject = 1
}

run {
    val InScriptLambda = 1
}

if (scriptProperty > 0) {
    val InScriptIf = 1
}
